// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp-gen.cc, src/builtins/builtins-regexp-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::kNullTrustedPointerHandle;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BitField_bool_1_1, BitField_bool_2_1};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_RegExpConstructor_InterfaceDescriptor, Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_RegExpPrototypeCompile_InterfaceDescriptor,
    Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_0e5cf, __Cr_function_fn_2a477, __Cr_function_fn_dc6de,
};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_DescriptorIndexNameValue, optional_TNode_AllocationSite, optional_TNode_FixedArray,
    optional_TNode_HeapObject, optional_TNode_IntPtrT, optional_TNode_Map,
};
use crate::src::builtins::copies::lib::__utility::pair::{
    __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8,
    make_pair_MachineType_0d3f, make_pair_MachineType_984c, make_pair_MachineType_TNode_FixedArray_ref,
    make_pair_MachineType_TNode_Int32T, make_pair_MachineType_TNode_Int32T_ref, make_pair_MachineType_TNode_JSArray,
    make_pair_MachineType_TNode_JSRegExp_ref, make_pair_MachineType_TNode_String__ref, make_pair_MachineType_ref_1188,
    make_pair_MachineType_ref_205f, make_pair_MachineType_ref_5a08, make_pair_MachineType_ref_TNode_Int32T_ref,
    make_pair_MachineType_ref_c751, pair_TNode_JSArray_1f9d, pair_TNode_RawPtrT_TNode_BoolT,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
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
use crate::src::builtins::copies::lib::tuple::{tie_TNode_RawPtrT_TNode_BoolT, tie_d015, tuple_19fe, tuple_9a6d};
use crate::src::builtins::copies::src::base::flags::{
    Flags_AllocationFlag_u8, base_Flags_Flag_u32_4ebe6, base_Flags_Flag_u32_94056,
};
use crate::src::builtins::copies::src::base::vector::Vector_DescriptorIndexNameValue;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_AtomRegExpData, TNode_JSRegExp, TNode_JSRegExpResult, TNode_Name, TNode_NativeContext,
    TNode_ReadOnly_InternalizedString, TNode_RegExpData, TNode_RegExpMatchInfo, TNode_TrustedObject,
    TNode_Union_Null_JSArray,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_34a6, CodeAssembler_CheckedNode_Context_1, CodeAssembler_CheckedNode_FixedArrayBase_1,
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_JSObject_1,
    CodeAssembler_CheckedNode_Number_1, CodeAssembler_CheckedNode_Object_1,
    CodeAssembler_CheckedNode_Union_SeqOneByteString_String__1, TypedCodeAssemblerVariable_BoolT,
    TypedCodeAssemblerVariable_FixedArray, TypedCodeAssemblerVariable_FixedArrayBase,
    TypedCodeAssemblerVariable_Int32T, TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_JSAny,
    TypedCodeAssemblerVariable_JSArray, TypedCodeAssemblerVariable_JSRegExp, TypedCodeAssemblerVariable_Number,
    TypedCodeAssemblerVariable_RegExpMatchInfo, TypedCodeAssemblerVariable_Smi, TypedCodeAssemblerVariable_String_,
    TypedCodeAssemblerVariable_TrustedPointerHandleT, TypedCodeAssemblerVariable_Uint32T,
    TypedCodeAssemblerVariable_UintPtrT, TypedCodeAssemblerVariable_Union_Null_JSArray,
};
use crate::src::builtins::copies::src::zone::zone_containers::ZoneVector_CodeAssemblerVariable_ptr;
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
    TNode_0ae0, TNode_BoolT, TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_HeapObject, TNode_Int32T,
    TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArray, TNode_JSObject, TNode_Map, TNode_MaybeObject,
    TNode_Number, TNode_Object, TNode_RawPtrT, TNode_Smi, TNode_String_, TNode_Uint32T, TNode_UintPtrT, TNode_Word32T,
    TNode_WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    branch_hint, goto_hint, kBitsPerByteLog2, kCharSize, kInt32Size, kTaggedSize, kUInt32Size,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, ScopedExceptionHandler,
    TypedCodeAssemblerVariable_Object, TypedCodeAssemblerVariable_RawPtrT, check_bounds,
};
use crate::src::copies::base::bits::CountTrailingZeros_i32_32;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_64ad2;
use crate::src::copies::lib::__optional::optional::optional_MachineType;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::handles::handles::Handle_Name;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::logging::counters::Counters;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, PACKED_ELEMENTS, UINT16_ELEMENTS, UINT8_ELEMENTS};
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_RegExpMatchInfo_Smi};
use crate::src::objects::instance_type::{ATOM_REG_EXP_DATA_TYPE, IR_REG_EXP_DATA_TYPE, JS_REG_EXP_TYPE};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResult, JSRegExpResultWithIndices, JSRegExp_Flag, RegExpData,
    reg_exp_data_type,
};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{String_, String__Encoding};
use crate::src::regexp::regexp::{RegExp, ResultsCache};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::code_entrypoint_tag::kRegExpEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::kCodeTrustedPointerTag;
use std::mem::offset_of;

impl Generate {
    // Tail calls the regular expression interpreter.
    // static
    pub unsafe fn RegExpInterpreterTrampoline(masm: *mut MacroAssembler) {
        let interpreter_code_entry = ExternalReference::re_match_for_call_from_js();
        MacroAssembler::Jump_ExternalReference_ref(masm, &raw const interpreter_code_entry);
    }

    // Tail calls the experimental regular expression engine.
    // static
    pub unsafe fn RegExpExperimentalTrampoline(masm: *mut MacroAssembler) {
        let interpreter_code_entry = ExternalReference::re_experimental_match_for_call_from_js();
        MacroAssembler::Jump_ExternalReference_ref(masm, &raw const interpreter_code_entry);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn SmiZero(this: *mut Self) -> TNode_Smi {
        CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0)
    }

    pub unsafe fn IntPtrZero(this: *mut Self) -> TNode_IntPtrT {
        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)
    }

    pub unsafe fn AllocateRegExpResult(
        this: *mut Self,
        context: TNode_Context,
        length: TNode_Smi,
        index: TNode_Smi,
        input: TNode_String_,
        regexp: TNode_JSRegExp,
        last_index: TNode_Number,
        has_indices: TNode_BoolT,
        elements_out: *mut TNode_FixedArray,
    ) -> TNode_JSRegExpResult {
        let mut result_has_indices = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut result_has_indices,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _result_has_indices = rt::guard(&raw mut result_has_indices);
        let mut allocated = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocated,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocated = rt::guard(&raw mut allocated);
        let elements_kind: ElementsKind = PACKED_ELEMENTS;
        let no_gc_site = optional_TNode_AllocationSite::new(nullopt);
        let length_intptr = CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, length);
        let mut var_array = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut var_array, &raw mut (*this).base.base_CodeAssembler);
        let _var_array = rt::guard(&raw mut var_array);
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArrayBase);
        TypedCodeAssemblerVariable_FixedArrayBase::ctor(
            &raw mut var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(&raw mut var_elements);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_indices),
            &raw mut result_has_indices,
            goto_hint::kFallthrough,
        );
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(CodeStubAssembler::LoadNativeContext(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                Context::REGEXP_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut t_2: pair_TNode_JSArray_1f9d = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
            this as *mut CodeStubAssembler,
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            JSRegExpResult::kSize,
        );
        tuple_9a6d::op_assign_TNode_JSArray_f0d8(
            &mut tie_d015(&raw mut var_array, &raw mut var_elements),
            &raw mut t_2,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocated);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut result_has_indices);
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(CodeStubAssembler::LoadNativeContext(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                Context::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut t_4: pair_TNode_JSArray_1f9d = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
            this as *mut CodeStubAssembler,
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            JSRegExpResultWithIndices::kSize,
        );
        tuple_9a6d::op_assign_TNode_JSArray_f0d8(
            &mut tie_d015(&raw mut var_array, &raw mut var_elements),
            &raw mut t_4,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocated);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut allocated);
        let result = CodeAssembler::UncheckedCast_JSRegExpResult_JSArray(
            &raw mut (*this).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_JSArray::value(&raw const var_array),
        );
        // Load undefined value once here to avoid multiple LoadRoots.
        let undefined_value = CodeAssembler::UncheckedCast_Oddball_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::LoadRoot(&raw mut (*this).base.base_CodeAssembler, root_index::kUndefinedValue),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResult::kIndexOffset,
            index,
        );
        // TODO(jgruber,turbofan): Could skip barrier but the MemoryOptimizer
        // complains.
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResult::kInputOffset,
            TNode_Object::new_String_(input),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Oddball(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResult::kGroupsOffset,
            undefined_value,
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResult::kRegexpInputOffset,
            TNode_Object::new_String_(input),
        );
        // If non-smi last_index then store an SmiZero instead.
        let last_index_smi: TNode_Smi = {
            rt::large_temp!(t_5, __Cr_function_fn_2a477);
            rt::large_temp!(t_6, __Cr_function_fn_2a477);
            CodeStubAssembler::Select_Smi(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Number(last_index),
                ),
                {
                    __Cr_function_fn_2a477::__Cr_ctor_Lambda_void_Lambda_647_093f0(
                        t_5.p(),
                        RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122 { this_: this, last_index },
                    );
                    t_5.live()
                },
                {
                    __Cr_function_fn_2a477::__Cr_ctor_Lambda_void_Lambda_647_986c0(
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
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResult::kRegexpLastIndexOffset,
            last_index_smi,
        );
        let mut finish_initialization = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut finish_initialization,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _finish_initialization = rt::guard(&raw mut finish_initialization);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_indices),
            &raw mut finish_initialization,
            goto_hint::kLabel,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Oddball(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResultWithIndices::kIndicesOffset,
            undefined_value,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut finish_initialization);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut finish_initialization);
        CodeStubAssembler::FillFixedArrayWithValue_IntPtrT_TNode_FixedArrayBase(
            this as *mut CodeStubAssembler,
            elements_kind,
            TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
            Self::IntPtrZero(this),
            length_intptr,
            root_index::kUndefinedValue,
        );
        if !elements_out.is_null() {
            *elements_out = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
                    rt::EMPTY.as_ptr(),
                ),
            );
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
        CodeAssembler::Cast_Number(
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
    pub unsafe fn call(this: *const Self) -> TNode_Smi { RegExpBuiltinsAssembler::SmiZero((*this).this_) }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn FastLoadLastIndexBeforeSmiCheck(this: *mut Self, regexp: TNode_JSRegExp) -> TNode_Object {
        // Load the in-object field.
        CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExp(regexp),
            RegExpBuiltinsAssembler_FastLoadLastIndexBeforeSmiCheck_field_offset,
        )
    }
}

// Load the in-object field.
pub const RegExpBuiltinsAssembler_FastLoadLastIndexBeforeSmiCheck_field_offset: i32 = JSRegExp::kLastIndexOffset;

impl RegExpBuiltinsAssembler {
    pub unsafe fn SlowLoadLastIndex(this: *mut Self, context: TNode_Context, regexp: TNode_JSAny) -> TNode_JSAny {
        CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            regexp,
            Handle_Name::new_InternalizedString(FactoryBase_Factory::lastIndex_string(Isolate::factory(
                CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler),
            )
                as *mut FactoryBase_Factory)),
        )
    }

    // The fast-path of StoreLastIndex when regexp is guaranteed to be an unmodified
    // JSRegExp instance.
    pub unsafe fn FastStoreLastIndex(this: *mut Self, regexp: TNode_JSRegExp, value: TNode_Smi) {
        // Store the in-object field.
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExp(regexp),
            RegExpBuiltinsAssembler_FastStoreLastIndex_field_offset,
            value,
        );
    }
}

// Store the in-object field.
pub const RegExpBuiltinsAssembler_FastStoreLastIndex_field_offset: i32 = JSRegExp::kLastIndexOffset;

impl RegExpBuiltinsAssembler {
    pub unsafe fn SlowStoreLastIndex(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSAny,
        value: TNode_Object,
    ) {
        let name = TNode_String_::new_InternalizedString(CodeAssembler::HeapConstantNoHole_InternalizedString(
            &raw mut (*this).base.base_CodeAssembler,
            FactoryBase_Factory::lastIndex_string(Isolate::factory(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )) as *mut FactoryBase_Factory),
        ));
        CodeStubAssembler::SetPropertyStrict(
            this as *mut CodeStubAssembler,
            context,
            regexp,
            TNode_Object::new_String_(name),
            value,
        );
    }

    pub unsafe fn LoadRegExpDataFromObject(this: *mut Self, object: TNode_HeapObject, offset: i32) -> TNode_RegExpData {
        CodeStubAssembler::LoadTrustedPointerFromObject_7_7(this as *mut CodeStubAssembler, object, offset)
    }

    // On a hit, sets {var_result} to a fresh array over the cached parts and jumps
    // to {if_found}. On a miss, falls through. Mirrors ResultsCache::Lookup.
    pub unsafe fn TryRegExpSplitCacheLookup(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        data: TNode_RegExpData,
        mut string: TNode_String_,
        var_result: *mut TypedCodeAssemblerVariable_JSArray,
        if_found: *mut CodeAssemblerLabel,
    ) {
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut cache =
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::LoadRoot(&raw mut (*this).base.base_CodeAssembler, root_index::kRegExpSplitCache),
                rt::EMPTY.as_ptr(),
            ));
        // The cache is allocated on the first Enter; until then there is nothing to
        // probe.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_FixedArray(cache),
                TNode_0ae0::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37ded.p() }),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let mut key_pattern = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_RegExpData(data),
            offset_of!(RegExpData, wrapper_) as i32,
        );
        let hash = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeStubAssembler::LoadNameHashAssumeComputed(
                    this as *mut CodeStubAssembler,
                    TNode_Name::new_String_(string),
                )),
            )),
        );
        let kSizeMask: i32 = ResultsCache::kRegExpSplitResultsCacheSize - 1;
        let kSlotsPerEntry: i32 = ResultsCache::kArrayEntriesPerCacheEntry;
        let first_index = CodeAssembler::WordAnd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                hash,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kSizeMask as isize),
            ),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                !kSlotsPerEntry.wrapping_sub(1) as isize,
            ),
        );
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArray);
        TypedCodeAssemblerVariable_FixedArray::ctor(&raw mut var_elements, &raw mut (*this).base.base_CodeAssembler);
        let _var_elements = rt::guard(&raw mut var_elements);
        let mut var_last_match_cache = rt::room!(TypedCodeAssemblerVariable_FixedArray);
        TypedCodeAssemblerVariable_FixedArray::ctor(
            &raw mut var_last_match_cache,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_match_cache = rt::guard(&raw mut var_last_match_cache);
        let mut found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut found,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_elements as *mut CodeAssemblerVariable,
                    &raw mut var_last_match_cache as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found = rt::guard(&raw mut found);
        let probe = RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda {
            this_: this,
            cache: &raw mut cache,
            string: &raw mut string,
            key_pattern: &raw mut key_pattern,
            var_elements: &raw mut var_elements,
            var_last_match_cache: &raw mut var_last_match_cache,
            found: &raw mut found,
        };
        let mut try_second = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_second,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_second = rt::guard(&raw mut try_second);
        RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda::call(
            &raw const probe,
            first_index,
            &raw mut try_second,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_second);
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
            &raw mut miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found);
        Self::ReplayLastMatchInfo(
            this,
            context,
            string,
            TypedCodeAssemblerVariable_FixedArray::value(&raw const var_last_match_cache),
        );
        // Enter made the elements copy-on-write, so the result can share them: a
        // write copies the backing store instead of clobbering the entry.
        let elements = TypedCodeAssemblerVariable_FixedArray::value(&raw const var_elements);
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
            this as *mut CodeStubAssembler,
            PACKED_ELEMENTS,
            CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
        );
        TypedCodeAssemblerVariable_JSArray::op_assign(
            var_result,
            CodeStubAssembler::AllocateJSArray_TNode_Map(
                this as *mut CodeStubAssembler,
                array_map,
                TNode_FixedArrayBase::new_FixedArray(elements),
                CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::LoadFixedArrayBaseLength(
                        this as *mut CodeStubAssembler,
                        TNode_FixedArrayBase::new_FixedArray(elements),
                    ),
                ),
                optional_TNode_AllocationSite::new(nullopt),
                JSArray::kHeaderSize,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_found);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut miss);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub cache: *mut TNode_FixedArray,
    pub string: *mut TNode_String_,
    pub key_pattern: *mut TNode_Object,
    pub var_elements: *mut TypedCodeAssemblerVariable_FixedArray,
    pub var_last_match_cache: *mut TypedCodeAssemblerVariable_FixedArray,
    pub found: *mut CodeAssemblerLabel,
}

impl RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT, if_no_match: *mut CodeAssemblerLabel) {
        let key_string = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).cache,
            index,
            ResultsCache::kStringOffset * kTaggedSize,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(key_string),
                TNode_0ae0::new_String_(*(*this).string),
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
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(pattern),
                TNode_0ae0::new_Object(*(*this).key_pattern),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a440.p() }),
            )),
            if_no_match,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_FixedArray::op_assign(
            (*this).var_elements,
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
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
        TypedCodeAssemblerVariable_FixedArray::op_assign(
            (*this).var_last_match_cache,
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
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
    // Restores LastMatchInfo from a SnapshotLastMatchInfo result. An empty
    // snapshot means the split loop never matched, so LastMatchInfo is left alone.
    pub unsafe fn ReplayLastMatchInfo(
        this: *mut Self,
        context: TNode_Context,
        subject: TNode_String_,
        last_match_cache: TNode_FixedArray,
    ) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let register_count = CodeStubAssembler::LoadFixedArrayBaseLength(
            this as *mut CodeStubAssembler,
            TNode_FixedArrayBase::new_FixedArray(last_match_cache),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(register_count),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        let mut match_info = CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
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
            TNode_HeapObject::new_RegExpMatchInfo(match_info),
            TaggedArrayBase_RegExpMatchInfo_Smi::OffsetOfElementAt(0),
            TNode_HeapObject::new_FixedArray(last_match_cache),
            TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(0),
            register_count,
            UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    // Records the match LastMatchInfo currently holds, for a later hit to replay.
    // Returns the empty array if the split loop never matched.
    pub unsafe fn SnapshotLastMatchInfo(
        this: *mut Self,
        context: TNode_Context,
        did_match: TNode_BoolT,
    ) -> TNode_FixedArray {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_FixedArray);
        TypedCodeAssemblerVariable_FixedArray::ctor_TNode_FixedArray(
            &raw mut var_result,
            TNode_FixedArray::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(did_match),
            &raw mut done,
            goto_hint::kNone,
        );
        let match_info = CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let register_count = CodeStubAssembler::PositiveSmiUntag(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadObjectField_Smi(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpMatchInfo(match_info),
                offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
            ),
        );
        let snapshot = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
            &mut CodeAssembler::Cast_FixedArrayBase(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    this as *mut CodeStubAssembler,
                    PACKED_ELEMENTS,
                    register_count,
                    Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                    optional_TNode_Map::new(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Both sides hold the capture offsets as Smis.
        CodeStubAssembler::CopyRange_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_FixedArray(snapshot),
            TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(0),
            TNode_HeapObject::new_RegExpMatchInfo(match_info),
            TaggedArrayBase_RegExpMatchInfo_Smi::OffsetOfElementAt(0),
            register_count,
            UPDATE_WRITE_BARRIER,
        );
        TypedCodeAssemblerVariable_FixedArray::op_assign(&raw mut var_result, snapshot);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_FixedArray::value(&raw const var_result)
    }

    pub unsafe fn LoadCaptureCount(this: *mut Self, data: TNode_RegExpData) -> TNode_Smi {
        rt::large_temp!(t_1, __Cr_function_fn_2a477);
        rt::large_temp!(t_2, __Cr_function_fn_2a477);
        CodeStubAssembler::Select_Smi(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Smi(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    offset_of!(RegExpData, type_tag_) as i32,
                ),
                CodeAssembler::compiler_SmiConstant_Type_Type_667_6d8eb(
                    &raw mut (*this).base.base_CodeAssembler,
                    reg_exp_data_type::ATOM,
                ),
            ),
            {
                __Cr_function_fn_2a477::__Cr_ctor_Lambda_void_Lambda_647_5c8cc(
                    t_1.p(),
                    RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309 { this_: this },
                );
                t_1.live()
            },
            {
                __Cr_function_fn_2a477::__Cr_ctor_Lambda_void_Lambda_647_54ad1(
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
    pub unsafe fn call(this: *const Self) -> TNode_Smi {
        CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, JSRegExp::kAtomCaptureCount)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub data: TNode_RegExpData,
}

impl RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Smi {
        CodeStubAssembler::LoadObjectField_Smi(
            (*this).this_ as *mut CodeStubAssembler,
            TNode_HeapObject::new_RegExpData((*this).data),
            offset_of!(IrRegExpData, capture_count_) as i32,
        )
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn RegistersForCaptureCount(this: *mut Self, capture_count: TNode_Smi) -> TNode_Smi {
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
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        match_info: TNode_RegExpMatchInfo,
        string: TNode_String_,
        last_index: TNode_Number,
    ) -> TNode_JSRegExpResult {
        let mut named_captures = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut named_captures,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _named_captures = rt::guard(&raw mut named_captures);
        let mut maybe_build_indices = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_build_indices,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_build_indices = rt::guard(&raw mut maybe_build_indices);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let num_indices = CodeStubAssembler::PositiveSmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpMatchInfo(match_info),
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
        let first = CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_e1a4(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::SubString,
                TNode_Object::new_Context(context),
                string,
                start,
                end,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Load flags and check if the result object needs to have indices.
        let flags = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSRegExp(regexp),
                offset_of!(JSRegExp, flags_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let has_indices =
            CodeStubAssembler::IsSetSmi(this as *mut CodeStubAssembler, flags, JSRegExp::kHasIndices as i32);
        let mut result_elements = TNode_FixedArray::new();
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
            TNode_Object::new_String_(first),
            UPDATE_WRITE_BARRIER,
        );
        // If no captures exist we can skip named capture handling as well.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                num_results,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            )),
            &raw mut maybe_build_indices,
            goto_hint::kNone,
        );
        // Store all remaining captures.
        let limit = num_indices;
        let mut var_from_cursor = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_from_cursor,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_from_cursor = rt::guard(&raw mut var_from_cursor);
        let mut var_to_cursor = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_to_cursor,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_to_cursor = rt::guard(&raw mut var_to_cursor);
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_from_cursor as *mut CodeAssemblerVariable,
                    &raw mut var_to_cursor as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        {
            let from_cursor = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_from_cursor);
            let to_cursor = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_to_cursor);
            let start_cursor = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
                this as *mut CodeStubAssembler,
                match_info,
                from_cursor,
                0,
            );
            let mut next_iter = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next_iter,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_iter = rt::guard(&raw mut next_iter);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    start_cursor,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, -1),
                )),
                &raw mut next_iter,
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
                CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Object_e1a4(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::SubString,
                        TNode_Object::new_Context(context),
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
                TNode_Object::new_String_(capture),
                UPDATE_WRITE_BARRIER,
                0,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next_iter);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next_iter);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_from_cursor,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    from_cursor,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                ),
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_to_cursor,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    to_cursor,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_from_cursor)),
                    TNode_WordT::new_IntPtrT(limit),
                )),
                &raw mut loop_,
                &raw mut named_captures,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut named_captures);
        {
            let data = Self::LoadRegExpDataFromObject(
                this,
                TNode_HeapObject::new_JSRegExp(regexp),
                offset_of!(JSRegExp, data_) as i32,
            );
            CodeStubAssembler::FastCheck(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::HasInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    IR_REG_EXP_DATA_TYPE,
                ),
            );
            // The names fixed array associates names at even indices with a capture
            // index at odd indices.
            let maybe_names = CodeStubAssembler::LoadProtectedPointerField_Union_Smi_TrustedFixedArray(
                this as *mut CodeStubAssembler,
                TNode_TrustedObject::new_RegExpData(data),
                offset_of!(IrRegExpData, capture_name_map_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Union_Smi_TrustedFixedArray(maybe_names),
                    TNode_0ae0::new_Smi(Self::SmiZero(this)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_956ea.p() }),
                )),
                &raw mut maybe_build_indices,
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
            let num_properties =
                CodeAssembler::WordSar_TNode_IntPtrT_i32(&raw mut (*this).base.base_CodeAssembler, names_length, 1);
            let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
            let map =
                CodeStubAssembler::LoadSlowObjectWithNullPrototypeMap(this as *mut CodeStubAssembler, native_context);
            let mut properties = TNode_HeapObject::new();
            properties = TNode_HeapObject::new_NameDictionary(CodeStubAssembler::AllocateNameDictionary_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                num_properties,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ));
            let group_object = CodeStubAssembler::AllocateJSObjectFromMap(
                this as *mut CodeStubAssembler,
                map,
                optional_TNode_HeapObject::new_TNode_HeapObject_ref_0(properties),
                optional_TNode_FixedArray::new_nullopt_t(nullopt),
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kNoSlackTracking,
            );
            CodeStubAssembler::StoreObjectField_TNode_Object(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSRegExpResult(result),
                JSRegExpResult::kGroupsOffset,
                TNode_Object::new_JSObject(group_object),
            );
            let mut var_i = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_i,
                Self::IntPtrZero(this),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_i = rt::guard(&raw mut var_i);
            let mut inner_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut inner_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_i as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _inner_loop = rt::guard(&raw mut inner_loop);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut inner_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut inner_loop);
            {
                let i = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_i);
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
                    CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        TorqueGeneratedExportedMacrosAssembler::LoadTrustedFixedArrayObjects(
                            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                            names,
                            i,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                let index = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadTrustedFixedArrayObjects(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        names,
                        i_plus_1,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
                let capture = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_Object(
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
                // At this point the spec says to call CreateDataProperty. However, we can
                // skip most of the steps and go straight to adding/updating a dictionary
                // entry because we know a bunch of useful facts:
                // - All keys are non-numeric internalized strings
                // - Receiver has no prototype
                // - Receiver isn't used as a prototype
                // - Receiver isn't any special object like a Promise intrinsic object
                // - Receiver is extensible
                // - Receiver has no interceptors
                let mut add_dictionary_property_slow = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut add_dictionary_property_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _add_dictionary_property_slow = rt::guard(&raw mut add_dictionary_property_slow);
                let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(
                    &raw mut var_name_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name_index = rt::guard(&raw mut var_name_index);
                let mut add_name_entry = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut add_name_entry,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _add_name_entry = rt::guard(&raw mut add_name_entry);
                let mut duplicate_name = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut duplicate_name,
                    &raw mut (*this).base.base_CodeAssembler,
                    &raw mut var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _duplicate_name = rt::guard(&raw mut duplicate_name);
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next = rt::guard(&raw mut next);
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode_Name::new_String_(name),
                    &raw mut duplicate_name,
                    &raw mut var_name_index,
                    &raw mut add_name_entry,
                    CodeStubAssembler::kFindExistingOrInsertionIndex,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut duplicate_name);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        TNode_Object::new_HeapObject(capture),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_965bd.p(),
                        }),
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                    TNode_Object::new_HeapObject(capture),
                    UPDATE_WRITE_BARRIER,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut add_name_entry);
                CodeStubAssembler::AddToDictionary_NameDictionary(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode_Name::new_String_(name),
                    TNode_Object::new_HeapObject(capture),
                    &raw mut add_dictionary_property_slow,
                    optional_TNode_IntPtrT::new_TNode_IntPtrT_0(TypedCodeAssemblerVariable_IntPtrT::value(
                        &raw const var_name_index,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
                TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut var_i, i_plus_2);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_i)),
                        TNode_WordT::new_IntPtrT(names_length),
                    )),
                    &raw mut maybe_build_indices,
                    &raw mut inner_loop,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut add_dictionary_property_slow);
                // If the dictionary needs resizing, the above Add call will jump here
                // before making any changes. This shouldn't happen because we allocated
                // the dictionary with enough space above.
                CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut maybe_build_indices);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_indices),
            &raw mut out,
            goto_hint::kLabel,
        );
        let indices = CodeAssembler::UncheckedCast_JSRegExpResultIndices_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_3a4c(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kRegExpBuildIndices,
                TNode_Object::new_Context(context),
                regexp,
                match_info,
            ),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSRegExpResult(result),
            JSRegExpResultWithIndices::kIndicesOffset,
            TNode_Object::new_JSRegExpResultIndices(indices),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        result
    }

    pub unsafe fn GetStringPointers(
        this: *mut Self,
        string_data: TNode_RawPtrT,
        offset: TNode_IntPtrT,
        last_index: TNode_IntPtrT,
        string_length: TNode_IntPtrT,
        encoding: String__Encoding,
        var_string_start: *mut TypedCodeAssemblerVariable_RawPtrT,
        var_string_end: *mut TypedCodeAssemblerVariable_RawPtrT,
    ) {
        let kind: ElementsKind =
            if encoding as i32 == String_::ONE_BYTE_ENCODING as i32 { UINT8_ELEMENTS } else { UINT16_ELEMENTS };
        let from_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, offset, last_index),
            kind,
            0,
        );
        TypedCodeAssemblerVariable_RawPtrT::op_assign(
            var_string_start,
            CodeAssembler::ReinterpretCast_RawPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_RawPtrT(string_data),
                    TNode_WordT::new_IntPtrT(from_offset),
                )
                .to_Node_ptr(),
            ),
        );
        let to_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, offset, string_length),
            kind,
            0,
        );
        TypedCodeAssemblerVariable_RawPtrT::op_assign(
            var_string_end,
            CodeAssembler::ReinterpretCast_RawPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_RawPtrT(string_data),
                    TNode_WordT::new_IntPtrT(to_offset),
                )
                .to_Node_ptr(),
            ),
        );
    }

    pub unsafe fn LoadOrAllocateRegExpResultVector(
        this: *mut Self,
        register_count: TNode_Smi,
    ) -> pair_TNode_RawPtrT_TNode_BoolT {
        let mut if_dynamic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_dynamic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dynamic = rt::guard(&raw mut if_dynamic);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let mut var_is_dynamic = rt::room!(TypedCodeAssemblerVariable_BoolT);
        TypedCodeAssemblerVariable_BoolT::ctor_TNode_BoolT(
            &raw mut var_is_dynamic,
            CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base_CodeAssembler),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_is_dynamic = rt::guard(&raw mut var_is_dynamic);
        let mut var_vector = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor_TNode_RawPtrT(
            &raw mut var_vector,
            CodeAssembler::UncheckedCast_RawPtrT_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_vector = rt::guard(&raw mut var_vector);
        // Too large?
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiAbove(
                this as *mut CodeStubAssembler,
                register_count,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Isolate::kJSRegexpStaticOffsetsVectorSize,
                ),
            )),
            &raw mut if_dynamic,
            goto_hint::kFallthrough,
        );
        let address_of_regexp_static_result_offsets_vector = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::address_of_regexp_static_result_offsets_vector(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        TypedCodeAssemblerVariable_RawPtrT::op_assign(
            &raw mut var_vector,
            CodeAssembler::UncheckedCast_RawPtrT(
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
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_RawPtrT(TypedCodeAssemblerVariable_RawPtrT::value(&raw const var_vector)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut if_dynamic,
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
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_dynamic);
        TypedCodeAssemblerVariable_BoolT::op_assign(
            &raw mut var_is_dynamic,
            CodeAssembler::Int32TrueConstant(&raw mut (*this).base.base_CodeAssembler),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        TypedCodeAssemblerVariable_RawPtrT::op_assign(
            &raw mut var_vector,
            CodeAssembler::UncheckedCast_RawPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallCFunction_3c34(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::ExternalConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        ExternalReference::allocate_regexp_result_vector(),
                    )
                    .to_Node_ptr(),
                    optional_MachineType::new_MachineType_0(MachineType::Pointer()),
                    make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
                    make_pair_MachineType_TNode_Int32T(
                        MachineType::Uint32(),
                        CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, register_count),
                    ),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        pair_TNode_RawPtrT_TNode_BoolT::new_TNode_RawPtrT_TNode_BoolT_0(
            TypedCodeAssemblerVariable_RawPtrT::value(&raw const var_vector),
            TypedCodeAssemblerVariable_BoolT::value(&raw const var_is_dynamic),
        )
    }

    pub unsafe fn FreeRegExpResultVector(this: *mut Self, result_vector: TNode_RawPtrT, is_dynamic: TNode_BoolT) {
        let mut if_dynamic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_dynamic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dynamic = rt::guard(&raw mut if_dynamic);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(is_dynamic),
            &raw mut if_dynamic,
            goto_hint::kFallthrough,
        );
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
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_dynamic);
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::CallCFunction_0287(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::free_regexp_result_vector(),
            )
            .to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::Pointer()),
            make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                result_vector,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
    }
}

pub const kInt32SizeLog2: i32 = 2;

impl RegExpBuiltinsAssembler {
    pub unsafe fn PrepareMatchInfo(
        this: *mut Self,
        context: TNode_Context,
        match_info: TNode_RegExpMatchInfo,
        register_count: TNode_Smi,
        subject: TNode_String_,
    ) -> TNode_RegExpMatchInfo {
        let mut var_match_info = rt::room!(TypedCodeAssemblerVariable_RegExpMatchInfo);
        TypedCodeAssemblerVariable_RegExpMatchInfo::ctor_TNode_RegExpMatchInfo(
            &raw mut var_match_info,
            match_info,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_match_info = rt::guard(&raw mut var_match_info);
        // Check that the last match info has space for the capture registers.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            let available_slots = CodeStubAssembler::LoadWordArrayLength_RegExpMatchInfo(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_RegExpMatchInfo::value(&raw const var_match_info),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(
                        this as *mut CodeStubAssembler,
                        register_count,
                    )),
                    TNode_WordT::new_IntPtrT(available_slots),
                )),
                &raw mut next,
                goto_hint::kLabel,
            );
            // Grow.
            TypedCodeAssemblerVariable_RegExpMatchInfo::op_assign(
                &raw mut var_match_info,
                CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::CallRuntime_Object_7a5a(
                            &raw mut (*this).base.base_CodeAssembler,
                            Runtime::kRegExpGrowRegExpMatchInfo,
                            TNode_Object::new_Context(context),
                            TypedCodeAssemblerVariable_RegExpMatchInfo::value(&raw const var_match_info),
                            register_count,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_RegExpMatchInfo(TypedCodeAssemblerVariable_RegExpMatchInfo::value(
                &raw const var_match_info,
            )),
            offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
            register_count,
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_RegExpMatchInfo(TypedCodeAssemblerVariable_RegExpMatchInfo::value(
                &raw const var_match_info,
            )),
            offset_of!(RegExpMatchInfo, last_subject_) as i32,
            TNode_Object::new_String_(subject),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_RegExpMatchInfo(TypedCodeAssemblerVariable_RegExpMatchInfo::value(
                &raw const var_match_info,
            )),
            offset_of!(RegExpMatchInfo, last_input_) as i32,
            TNode_Object::new_String_(subject),
        );
        TypedCodeAssemblerVariable_RegExpMatchInfo::value(&raw const var_match_info)
    }

    pub unsafe fn InitializeMatchInfoFromRegisters(
        this: *mut Self,
        context: TNode_Context,
        match_info: TNode_RegExpMatchInfo,
        register_count: TNode_Smi,
        subject: TNode_String_,
        result_offsets_vector: TNode_RawPtrT,
    ) -> TNode_RegExpMatchInfo {
        let mut prepared_match_info = Self::PrepareMatchInfo(this, context, match_info, register_count, subject);
        // Fill match and capture offsets in match_info. They are located in the
        // region:
        //
        //   result_offsets_vector + 0
        //   ...
        //   result_offsets_vector + register_count * kInt32Size.
        {
            // The offset within result_offsets_vector.
            let loop_start = CodeAssembler::UncheckedCast_IntPtrT_RawPtrT(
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
            let mut var_to_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_to_offset,
                to_offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_to_offset = rt::guard(&raw mut var_to_offset);
            let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[&raw mut var_to_offset as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            {
                rt::large_temp!(t_1, __Cr_function_fn_dc6de);
                __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_6c833(
                    t_1.p(),
                    RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda {
                        this_: this,
                        prepared_match_info: &raw mut prepared_match_info,
                        var_to_offset: &raw mut var_to_offset,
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
    pub prepared_match_info: *mut TNode_RegExpMatchInfo,
    pub var_to_offset: *mut TypedCodeAssemblerVariable_IntPtrT,
}

impl RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current_register_address: TNode_IntPtrT) {
        let value = CodeAssembler::UncheckedCast_Int32T(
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
            TypedCodeAssemblerVariable_IntPtrT::value((*this).var_to_offset).to_Node_ptr(),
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
    pub unsafe fn RegExpExecInternal_Single(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        string: TNode_String_,
        last_index: TNode_Number,
        if_not_matched: *mut CodeAssemblerLabel,
    ) -> TNode_RegExpMatchInfo {
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let mut not_matched = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_matched,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_matched = rt::guard(&raw mut not_matched);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_RegExpMatchInfo);
        TypedCodeAssemblerVariable_RegExpMatchInfo::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let data = Self::LoadRegExpDataFromObject(
            this,
            TNode_HeapObject::new_JSRegExp(regexp),
            offset_of!(JSRegExp, data_) as i32,
        );
        let register_count_per_match = Self::RegistersForCaptureCount(this, Self::LoadCaptureCount(this, data));
        // Allocate space for one match.
        let result_offsets_vector_length = register_count_per_match;
        let mut result_offsets_vector = TNode_RawPtrT::new();
        let mut result_offsets_vector_is_dynamic = TNode_BoolT::new();
        let mut t_2: pair_TNode_RawPtrT_TNode_BoolT =
            Self::LoadOrAllocateRegExpResultVector(this, result_offsets_vector_length);
        tuple_19fe::op_assign_TNode_RawPtrT_TNode_BoolT_0(
            &mut tie_TNode_RawPtrT_TNode_BoolT(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t_2,
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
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
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_UintPtrT(num_matches),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut not_matched,
                goto_hint::kNone,
            );
            let last_match_info = CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        context,
                        Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            TypedCodeAssemblerVariable_RegExpMatchInfo::op_assign(
                &raw mut var_result,
                Self::InitializeMatchInfoFromRegisters(
                    this,
                    context,
                    last_match_info,
                    register_count_per_match,
                    string,
                    result_offsets_vector,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_matched);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_not_matched);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        TypedCodeAssemblerVariable_RegExpMatchInfo::value(&raw const var_result)
    }

    pub unsafe fn RegExpExecInternal(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        data: TNode_RegExpData,
        string: TNode_String_,
        last_index: TNode_Number,
        result_offsets_vector: TNode_RawPtrT,
        result_offsets_vector_length: TNode_Int32T,
    ) -> TNode_UintPtrT {
        let mut to_direct = rt::room!(ToDirectStringAssembler);
        ToDirectStringAssembler::ctor(
            &raw mut to_direct,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            string,
            base_Flags_Flag_u32_94056::new(),
        );
        let _to_direct = rt::guard(&raw mut to_direct);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor_TNode_UintPtrT(
            &raw mut var_result,
            CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let mut atom = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut atom,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _atom = rt::guard(&raw mut atom);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut retry_experimental = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut retry_experimental,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _retry_experimental = rt::guard(&raw mut retry_experimental);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsNotSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Number(last_index),
            )),
            &raw mut out,
            goto_hint::kFallthrough,
        );
        let int_string_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string);
        let int_last_index = CodeStubAssembler::PositiveSmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
                &raw mut (*this).base.base_CodeAssembler,
                last_index,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(int_last_index),
                TNode_WordT::new_IntPtrT(int_string_length),
            )),
            &raw mut out,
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
        ToDirectStringAssembler::ToDirect(&raw mut to_direct);
        // Dispatch on the type of the RegExp.
        // Since the type tag is in trusted space, it is safe to interpret
        // RegExpData as IrRegExpData/AtomRegExpData in the respective branches
        // without checks.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            let mut unreachable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut unreachable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _unreachable = rt::guard(&raw mut unreachable);
            let tag = CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Smi(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    offset_of!(RegExpData, type_tag_) as i32,
                ),
            );
            let mut values: [i32; 3] = [
                reg_exp_data_type::IRREGEXP as i32,
                reg_exp_data_type::ATOM as i32,
                reg_exp_data_type::EXPERIMENTAL as i32,
            ];
            let mut labels: [*mut CodeAssemblerLabel; 3] = [&raw mut next, &raw mut atom, &raw mut next];
            CodeAssembler::Switch(
                &raw mut (*this).base.base_CodeAssembler,
                tag.to_Node_ptr(),
                &raw mut unreachable,
                &raw mut values as *const i32,
                &raw mut labels as *mut *mut CodeAssemblerLabel,
                size_of::<[i8; 3]>(),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut unreachable);
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        // Throw out attempts that cannot match without entering the engine, using
        // two filters built during compilation: (chars & mask) == value over the
        // next four characters, and a bitset of what a match can start with.  A
        // regexp may have either, both, or neither, and running both rejects more
        // than either does alone.  This is RegExpData::QuickCheckRejects in CSA.
        {
            let mut try_bitset = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut try_bitset,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_bitset = rt::guard(&raw mut try_bitset);
            let mut proceed = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut proceed,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _proceed = rt::guard(&raw mut proceed);
            // Most regexps have neither filter; see RegExpData::kHasQuickCheck.
            let internal_flags = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpData(data),
                offset_of!(RegExpData, internal_flags_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        internal_flags,
                        CodeAssembler::Uint32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            RegExpData::kHasQuickCheck,
                        ),
                    )),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut proceed,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(ToDirectStringAssembler::IsOneByte(&raw mut to_direct)),
                &raw mut proceed,
                goto_hint::kNone,
            );
            let actual_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                int_last_index,
                ToDirectStringAssembler::offset(&raw mut to_direct),
            );
            let remaining = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                int_string_length,
                int_last_index,
            );
            let string_data = ToDirectStringAssembler::PointerToData(&raw mut to_direct, &raw mut proceed);
            // Mask first.
            let mask = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpData(data),
                offset_of!(RegExpData, quick_check_mask_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(mask),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut try_bitset,
                goto_hint::kNone,
            );
            // Four characters have to be left to read four.  The bitset reads only
            // one, so a shorter tail skips ahead to it rather than giving up.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(remaining),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (kUInt32Size / kCharSize) as isize,
                    )),
                )),
                &raw mut try_bitset,
                goto_hint::kNone,
            );
            let expected = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpData(data),
                offset_of!(RegExpData, quick_check_value_) as i32,
            );
            let loaded_word = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                string_data.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(actual_index),
            );
            let masked_chars = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut (*this).base.base_CodeAssembler,
                loaded_word,
                mask,
            ));
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    masked_chars,
                    TNode_Word32T::new_Uint32T(expected),
                )),
                &raw mut try_bitset,
                &raw mut out,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_bitset);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(remaining),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut proceed,
                goto_hint::kNone,
            );
            let c = TNode_Uint32T::new_Uint8T(CodeAssembler::Load_Uint8T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                string_data.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(actual_index),
            ));
            // RegExpData::QuickCheckBitsetBit open-coded, since CSA cannot call it:
            // 'a' (97) is word 3, bit 1, so load at byte offset 12 and test 1 << 1.
            // This offset is computed rather than constant, and |data| is a trusted
            // object, so the bitset has to cover every value the load above can
            // produce.  It does: |c| is a byte, and the bitset has a bit per byte.
            let kBitsPerWordLog2: i32 = kInt32SizeLog2 + kBitsPerByteLog2;
            let word_index = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::WordShr_TNode_UintPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::ChangeUint32ToWord(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(c),
                    ),
                    TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBitsPerWordLog2 as isize,
                    )),
                )),
            );
            let word_offset = CodeAssembler::WordShl_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                word_index,
                TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kInt32SizeLog2 as isize,
                )),
            );
            let word = CodeStubAssembler::LoadObjectField_Uint32T_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_RegExpData(data),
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
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        word,
                        bit,
                    )),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut proceed,
                &raw mut out,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut proceed);
        }
        let mut var_string_start = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor(&raw mut var_string_start, &raw mut (*this).base.base_CodeAssembler);
        let _var_string_start = rt::guard(&raw mut var_string_start);
        let mut var_string_end = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor(&raw mut var_string_end, &raw mut (*this).base.base_CodeAssembler);
        let _var_string_end = rt::guard(&raw mut var_string_end);
        let mut var_code = rt::room!(TypedCodeAssemblerVariable_TrustedPointerHandleT);
        TypedCodeAssemblerVariable_TrustedPointerHandleT::ctor(
            &raw mut var_code,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_code = rt::guard(&raw mut var_code);
        let mut var_bytecode = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_bytecode, &raw mut (*this).base.base_CodeAssembler);
        let _var_bytecode = rt::guard(&raw mut var_bytecode);
        {
            let direct_string_data = ToDirectStringAssembler::PointerToData(&raw mut to_direct, &raw mut runtime);
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(&raw mut next);
            let mut if_isonebyte = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_isonebyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_isonebyte = rt::guard(&raw mut if_isonebyte);
            let mut if_istwobyte = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_istwobyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_istwobyte = rt::guard(&raw mut if_istwobyte);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(ToDirectStringAssembler::IsOneByte(&raw mut to_direct)),
                &raw mut if_isonebyte,
                &raw mut if_istwobyte,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isonebyte);
            Self::GetStringPointers(
                this,
                direct_string_data,
                ToDirectStringAssembler::offset(&raw mut to_direct),
                int_last_index,
                int_string_length,
                String_::ONE_BYTE_ENCODING,
                &raw mut var_string_start,
                &raw mut var_string_end,
            );
            TypedCodeAssemblerVariable_TrustedPointerHandleT::op_assign(
                &raw mut var_code,
                CodeStubAssembler::LoadObjectField_TrustedPointerHandleT(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    offset_of!(IrRegExpData, latin1_code_) as i32,
                ),
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_bytecode,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    offset_of!(IrRegExpData, latin1_bytecode_) as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_istwobyte);
            Self::GetStringPointers(
                this,
                direct_string_data,
                ToDirectStringAssembler::offset(&raw mut to_direct),
                int_last_index,
                int_string_length,
                String_::TWO_BYTE_ENCODING,
                &raw mut var_string_start,
                &raw mut var_string_end,
            );
            TypedCodeAssemblerVariable_TrustedPointerHandleT::op_assign(
                &raw mut var_code,
                CodeStubAssembler::LoadObjectField_TrustedPointerHandleT(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    offset_of!(IrRegExpData, uc16_code_) as i32,
                ),
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_bytecode,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_RegExpData(data),
                    offset_of!(IrRegExpData, uc16_bytecode_) as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_TrustedPointerHandleT(TypedCodeAssemblerVariable_TrustedPointerHandleT::value(
                    &raw const var_code,
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kNullTrustedPointerHandle as i32,
                )),
            )),
            &raw mut runtime,
            goto_hint::kNone,
        );
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::regexp_entry_native(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            ))),
            1,
        );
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
        let arg2 = TypedCodeAssemblerVariable_RawPtrT::value(&raw const var_string_start);
        // Argument 3: End of string data. This argument is ignored in the
        // interpreter.
        let arg3_type = type_ptr;
        let arg3 = TypedCodeAssemblerVariable_RawPtrT::value(&raw const var_string_end);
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
        let code = CodeAssembler::TrustedCast_Code_TrustedObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::ResolveTrustedPointerHandle(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_TrustedPointerHandleT::value(&raw const var_code),
                TrustedPointerTagRange::new(kCodeTrustedPointerTag),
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
        let result = CodeAssembler::UncheckedCast_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunctionWithoutFunctionDescriptor_bbd1(
                &raw mut (*this).base.base_CodeAssembler,
                code_entry.to_Node_ptr(),
                retval_type,
                make_pair_MachineType_ref_c751(arg0_type, arg0),
                make_pair_MachineType_ref_TNode_Int32T_ref(arg1_type, arg1),
                make_pair_MachineType_ref_205f(arg2_type, arg2),
                make_pair_MachineType_ref_205f(arg3_type, arg3),
                make_pair_MachineType_ref_205f(arg4_type, arg4),
                make_pair_MachineType_ref_TNode_Int32T_ref(arg5_type, arg5),
                make_pair_MachineType_ref_TNode_Int32T_ref(arg6_type, arg6),
                make_pair_MachineType_ref_1188(arg7_type, arg7),
                make_pair_MachineType_ref_5a08(arg8_type, arg8),
            ),
        );
        // Check the result.
        let int_result = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(result),
        );
        TypedCodeAssemblerVariable_UintPtrT::op_assign(
            &raw mut var_result,
            CodeAssembler::UncheckedCast_UintPtrT_IntPtrT(&raw mut (*this).base.base_CodeAssembler, int_result),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(int_result),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpFailure as isize,
                )),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        // GotoHint::kLabel since the other two states are 1. unlikely and 2. it's
        // okay to be a bit slower there.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(int_result),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpRetry as isize,
                )),
            )),
            &raw mut runtime,
            goto_hint::kLabel,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(int_result),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpException as isize,
                )),
            )),
            &raw mut if_exception,
            goto_hint::kNone,
        );
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(int_result),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpFallbackToExperimental as isize,
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut retry_experimental);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeAssembler::CallRuntime_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kThrowStackOverflow,
            TNode_Object::new_Context(context),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut retry_experimental);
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
        let result_as_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_d448(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kRegExpExperimentalOneshotExec,
                TNode_Object::new_Context(context),
                data,
                string,
                last_index,
                CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
            ),
            rt::EMPTY.as_ptr(),
        ));
        TypedCodeAssemblerVariable_UintPtrT::op_assign(
            &raw mut var_result,
            CodeAssembler::UncheckedCast_UintPtrT_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, result_as_smi),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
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
        let result_as_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_d448(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kRegExpExec,
                TNode_Object::new_Context(context),
                data,
                string,
                last_index,
                CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
            ),
            rt::EMPTY.as_ptr(),
        ));
        TypedCodeAssemblerVariable_UintPtrT::op_assign(
            &raw mut var_result,
            CodeAssembler::UncheckedCast_UintPtrT_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, result_as_smi),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut atom);
        TypedCodeAssemblerVariable_UintPtrT::op_assign(
            &raw mut var_result,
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
                CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
                    &raw mut (*this).base.base_CodeAssembler,
                    last_index,
                    rt::EMPTY.as_ptr(),
                )),
                result_offsets_vector,
                result_offsets_vector_length,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_result)
    }

    pub unsafe fn IsFastRegExpNoPrototype_TNode_Map(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_Object,
        map: TNode_Map,
    ) -> TNode_BoolT {
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_BoolT);
        TypedCodeAssemblerVariable_BoolT::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        TypedCodeAssemblerVariable_BoolT::op_assign(
            &raw mut var_result,
            CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base_CodeAssembler),
        );
        CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, &raw mut out);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let regexp_fun =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map = TNode_Object::new_7a61(CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(
            this as *mut CodeStubAssembler,
            regexp_fun,
        ));
        let has_initialmap = CodeStubAssembler::TaggedEqual(
            this as *mut CodeStubAssembler,
            TNode_0ae0::new_Map(map),
            TNode_0ae0::new_Object(initial_map),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28fa4.p() }),
        );
        TypedCodeAssemblerVariable_BoolT::op_assign(&raw mut var_result, has_initialmap);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_initialmap),
            &raw mut out,
            goto_hint::kFallthrough,
        );
        // The smi check is required to omit ToLength(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = Self::FastLoadLastIndexBeforeSmiCheck(
            this,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable_BoolT::op_assign(
            &raw mut var_result,
            CodeStubAssembler::TaggedIsPositiveSmi(this as *mut CodeStubAssembler, last_index),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        TypedCodeAssemblerVariable_BoolT::value(&raw const var_result)
    }

    pub unsafe fn IsFastRegExpNoPrototype(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_Object,
    ) -> TNode_BoolT {
        Self::IsFastRegExpNoPrototype_TNode_Map(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        )
    }

    pub unsafe fn BranchIfFastRegExp(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_HeapObject,
        map: TNode_Map,
        prototype_check_flags: base_Flags_Flag_u32_4ebe6,
        mut additional_property_to_check: optional_DescriptorIndexNameValue,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, if_ismodified);
        // This should only be needed for String.p.(split||matchAll), but we are
        // conservative here.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsRegExpSpeciesProtectorCellInvalid(
                this as *mut CodeStubAssembler,
            )),
            if_ismodified,
            goto_hint::kFallthrough,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let regexp_fun =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(this as *mut CodeStubAssembler, regexp_fun),
            rt::EMPTY.as_ptr(),
        ));
        let has_initialmap = CodeStubAssembler::TaggedEqual(
            this as *mut CodeStubAssembler,
            TNode_0ae0::new_Map(map),
            TNode_0ae0::new_Map(initial_map),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ceb80.p() }),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_initialmap),
            if_ismodified,
            goto_hint::kFallthrough,
        );
        // The smi check is required to omit ToLength(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = Self::FastLoadLastIndexBeforeSmiCheck(
            this,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsPositiveSmi(
                this as *mut CodeStubAssembler,
                last_index,
            )),
            if_ismodified,
            goto_hint::kFallthrough,
        );
        let initial_proto_initial_map =
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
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
        if additional_property_to_check.to_bool() {
            *(&raw mut properties_to_check as *mut PrototypeCheckAssembler_DescriptorIndexNameValue)
                .offset(property_count as isize) =
                *optional_DescriptorIndexNameValue::op_deref(&raw mut additional_property_to_check);
            property_count = property_count.wrapping_add(1);
        }
        let mut prototype_check_assembler = rt::room!(PrototypeCheckAssembler);
        PrototypeCheckAssembler::ctor(
            &raw mut prototype_check_assembler,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            prototype_check_flags,
            native_context,
            initial_proto_initial_map,
            Vector_DescriptorIndexNameValue::new(
                &raw mut properties_to_check as *mut PrototypeCheckAssembler_DescriptorIndexNameValue,
                property_count as usize,
            ),
        );
        let _prototype_check_assembler = rt::guard(&raw mut prototype_check_assembler);
        let prototype =
            TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(this as *mut CodeStubAssembler, map));
        PrototypeCheckAssembler::CheckAndBranch(
            &raw mut prototype_check_assembler,
            prototype,
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn BranchIfFastRegExpForSearch(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_HeapObject,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            base_Flags_Flag_u32_4ebe6::new_Flag(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
            optional_DescriptorIndexNameValue::new_DescriptorIndexNameValue_0(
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
        context: TNode_Context,
        object: TNode_HeapObject,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            base_Flags_Flag_u32_4ebe6::new_Flag(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
            optional_DescriptorIndexNameValue::new_DescriptorIndexNameValue_0(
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

    pub unsafe fn BranchIfFastRegExp_Strict(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_HeapObject,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            base_Flags_Flag_u32_4ebe6::new_Flag(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
            optional_DescriptorIndexNameValue::new(nullopt),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn BranchIfFastRegExp_Permissive(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_HeapObject,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            base_Flags_Flag_u32_4ebe6::new_Flag(PrototypeCheckAssembler::kCheckFull),
            optional_DescriptorIndexNameValue::new(nullopt),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn BranchIfRegExpResult(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_Object,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        // Could be a Smi.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            if_ismodified,
            goto_hint::kNone,
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let initial_regexp_result_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::REGEXP_RESULT_MAP_INDEX as i32,
        );
        let mut maybe_result_with_indices = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_result_with_indices,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_result_with_indices = rt::guard(&raw mut maybe_result_with_indices);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(map),
                TNode_0ae0::new_Object(initial_regexp_result_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7134.p() }),
            )),
            if_isunmodified,
            &raw mut maybe_result_with_indices,
            branch_hint::kTrue,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut maybe_result_with_indices);
        let initial_regexp_result_with_indices_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(map),
                TNode_0ae0::new_Object(initial_regexp_result_with_indices_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_423c9.p() }),
            )),
            if_isunmodified,
            if_ismodified,
            branch_hint::kNone,
        );
    }

    pub unsafe fn RegExpExecAtom(
        this: *mut Self,
        context: TNode_Context,
        data: TNode_AtomRegExpData,
        subject_string: TNode_String_,
        last_index: TNode_Smi,
        result_offsets_vector: TNode_RawPtrT,
        result_offsets_vector_length: TNode_Int32T,
    ) -> TNode_UintPtrT {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::re_atom_exec_raw(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let result = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_edab(
                &raw mut (*this).base.base_CodeAssembler,
                f.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::IntPtr()),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
                make_pair_MachineType_984c(MachineType::TaggedPointer(), data),
                make_pair_MachineType_TNode_String__ref(MachineType::TaggedPointer(), subject_string),
                make_pair_MachineType_TNode_Int32T(
                    MachineType::Int32(),
                    CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, last_index),
                ),
                __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                    MachineType::Pointer(),
                    result_offsets_vector,
                ),
                make_pair_MachineType_TNode_Int32T_ref(MachineType::Int32(), result_offsets_vector_length),
            ),
        );
        CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_IntPtrT(result))
    }
}

impl Generate {
    pub unsafe fn RegExpExecAtom(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(RegExpExecAtomAssembler);
        RegExpExecAtomAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RegExpExecAtom".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1340,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::RegExpExecAtom);
        RegExpExecAtomAssembler::GenerateRegExpExecAtomImpl(&raw mut assembler);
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
            TNode_HeapObject::new_JSRegExp(regexp),
            offset_of!(JSRegExp, data_) as i32,
        );
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base,
            CodeStubAssembler::HasInstanceType(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_RegExpData(data),
                ATOM_REG_EXP_DATA_TYPE,
            ),
        );
        let needle_string = CodeStubAssembler::LoadObjectField_String_(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_RegExpData(data),
            offset_of!(AtomRegExpData, pattern_) as i32,
        );
        let match_from = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_c04c(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::StringIndexOf,
                TNode_Object::new_Context(context),
                subject_string,
                needle_string,
                last_index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut if_failure = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_failure,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_failure = rt::guard(&raw mut if_failure);
        let mut if_success = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_success,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_success = rt::guard(&raw mut if_success);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                &raw mut (*this).base.base,
                match_from,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, -1),
            )),
            &raw mut if_failure,
            &raw mut if_success,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_success);
        let kNumRegisters: u32 = 2;
        let match_to = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base,
            match_from,
            CodeStubAssembler::LoadStringLengthAsSmi(&raw mut (*this).base.base, needle_string),
        );
        CodeStubAssembler::StoreObjectField(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_RegExpMatchInfo(match_info),
            offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
            CodeAssembler::SmiConstant_Tagged_Smi(
                &raw mut (*this).base.base.base_CodeAssembler,
                Smi::FromUInt(kNumRegisters),
            ),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_RegExpMatchInfo(match_info),
            offset_of!(RegExpMatchInfo, last_subject_) as i32,
            TNode_Object::new_String_(subject_string),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_RegExpMatchInfo(match_info),
            offset_of!(RegExpMatchInfo, last_input_) as i32,
            TNode_Object::new_String_(subject_string),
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
            TNode_Object::new_RegExpMatchInfo(match_info),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_failure);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSRegExp(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSRegExp {
        CodeAssembler::Parameter_JSRegExp(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_RegExpMatchInfo(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_RegExpMatchInfo {
        CodeAssembler::Parameter_RegExpMatchInfo(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn FlagsGetter(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSAny,
        is_fastpath: bool,
    ) -> TNode_String_ {
        let mut result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor(&raw mut result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        if is_fastpath {
            CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, &raw mut runtime);
        }
        let isolate = CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler);
        let int_one = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1);
        let mut var_length = rt::room!(TypedCodeAssemblerVariable_Uint32T);
        TypedCodeAssemblerVariable_Uint32T::ctor_TNode_Uint32T(
            &raw mut var_length,
            CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_length = rt::guard(&raw mut var_length);
        let mut var_flags = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_flags, &raw mut (*this).base.base_CodeAssembler);
        let _var_flags = rt::guard(&raw mut var_flags);
        if is_fastpath {
            let flags_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        regexp,
                        rt::EMPTY.as_ptr(),
                    )),
                    offset_of!(JSRegExp, flags_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_flags,
                CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, flags_smi),
            );
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kHasIndices,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_2 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kGlobal,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_3 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kIgnoreCase,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_4 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kLinear,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_5 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kMultiline,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_6 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kDotAll,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_7 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kUnicode,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_8 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kUnicodeSets,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_9 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kSticky,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
        } else {
            // Fall back to GetProperty stub on the slow-path.
            TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut var_flags, Self::IntPtrZero(this));
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_10 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"hasIndices".as_ptr(), __size_: 10 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kHasIndices as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_11 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"global".as_ptr(), __size_: 6 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_2 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kGlobal as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_12 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"ignoreCase".as_ptr(), __size_: 10 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_3 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kIgnoreCase as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_13 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"multiline".as_ptr(), __size_: 9 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_4 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kMultiline as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_14 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"dotAll".as_ptr(), __size_: 6 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_5 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kDotAll as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_15 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"unicode".as_ptr(), __size_: 7 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_6 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kUnicode as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_16 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"sticky".as_ptr(), __size_: 6 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_7 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kSticky as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_17 = rt::guard(&raw mut next);
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"unicodeSets".as_ptr(), __size_: 11 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_8 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kUnicodeSets as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_18 = rt::guard(&raw mut next);
                let flag_value = CodeAssembler::UncheckedCast_Word32T(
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
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32And_TNode_Word32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            flag_value,
                            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                                &raw mut (*this).base.base_CodeAssembler,
                                0xFF,
                            )),
                        ),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            0,
                        )),
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let flag = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        string_view { __data_: c"linear".as_ptr(), __size_: 6 },
                    )),
                ));
                let mut if_isflagset = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_9 = rt::guard(&raw mut if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(
                    this as *mut CodeStubAssembler,
                    flag,
                    &raw mut if_isflagset,
                    &raw mut next,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isflagset);
                TypedCodeAssemblerVariable_Uint32T::op_assign(
                    &raw mut var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kLinear as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
        }
        {
            let string =
                CodeAssembler_CheckedNode_Union_SeqOneByteString_String__1::to_TNode_SeqOneByteString_SeqOneByteString(
                    &mut CodeAssembler::Cast_Union_SeqOneByteString_String_(
                        &raw mut (*this).base.base_CodeAssembler,
                        TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                            TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
            let mut var_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_offset,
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
            let _var_offset = rt::guard(&raw mut var_offset);
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_19 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kHasIndices,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'd' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_20 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kGlobal,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'g' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_21 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kIgnoreCase,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'i' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_22 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kLinear,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'l' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_23 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kMultiline,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'm' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_24 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kDotAll,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b's' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_25 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kUnicode,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'u' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_26 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kUnicodeSets,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'v' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_27 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_flags)),
                        JSRegExp::kSticky,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'y' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable_IntPtrT::op_assign(
                    &raw mut var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            if is_fastpath {
                TypedCodeAssemblerVariable_String_::op_assign(
                    &raw mut result,
                    TNode_String_::new_SeqOneByteString(string),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
                TypedCodeAssemblerVariable_String_::op_assign(
                    &raw mut result,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::CallRuntime_Object_TNode_JSAny(
                            &raw mut (*this).base.base_CodeAssembler,
                            Runtime::kRegExpStringFromFlags,
                            TNode_Object::new_Context(context),
                            regexp,
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
                TypedCodeAssemblerVariable_String_::value(&raw const result)
            } else {
                TNode_String_::new_SeqOneByteString(string)
            }
        }
    }

    // https://tc39.es/ecma262/#sec-regexpinitialize
    // Runtime Semantics: RegExpInitialize ( obj, pattern, flags )
    pub unsafe fn RegExpInitialize(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        maybe_pattern: TNode_Object,
        maybe_flags: TNode_Object,
    ) -> TNode_Object {
        // Normalize pattern.
        let pattern: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_64ad2);
            CodeStubAssembler::Select_Object(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    maybe_pattern,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_adb93.p() }),
                ),
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_f2224(
                        t_1.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549 { this_: this },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_86969(
                        t_2.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550 { this_: this, context, maybe_pattern },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        // Normalize flags.
        let flags: TNode_Object = {
            rt::large_temp!(t_3, __Cr_function_fn_64ad2);
            rt::large_temp!(t_4, __Cr_function_fn_64ad2);
            CodeStubAssembler::Select_Object(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    maybe_flags,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32580.p() }),
                ),
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_02a6a(
                        t_3.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554 { this_: this },
                    );
                    t_3.live()
                },
                {
                    __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_777e5(
                        t_4.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555 { this_: this, context, maybe_flags },
                    );
                    t_4.live()
                },
                branch_hint::kNone,
            )
        };
        CodeAssembler::CallRuntime_Object_e9e6(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kRegExpInitializeAndCompile,
            TNode_Object::new_Context(context),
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
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_InternalizedString {
        CodeStubAssembler::EmptyStringConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: TNode_Context,
    pub maybe_pattern: TNode_Object,
}

impl RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_String_ {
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
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_InternalizedString {
        CodeStubAssembler::EmptyStringConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: TNode_Context,
    pub maybe_flags: TNode_Object,
}

impl RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_String_ {
        CodeStubAssembler::ToString_Inline(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).maybe_flags,
        )
    }
}

impl Generate {
    pub unsafe fn RegExpConstructor(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(RegExpConstructorAssembler);
        RegExpConstructorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RegExpConstructor".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1565,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::RegExpConstructor);
        RegExpConstructorAssembler::GenerateRegExpConstructorImpl(&raw mut assembler);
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
        let mut var_flags = rt::room!(TypedCodeAssemblerVariable_JSAny);
        TypedCodeAssemblerVariable_JSAny::ctor_TNode_JSAny(
            &raw mut var_flags,
            flags,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_flags = rt::guard(&raw mut var_flags);
        let mut var_pattern = rt::room!(TypedCodeAssemblerVariable_JSAny);
        TypedCodeAssemblerVariable_JSAny::ctor_TNode_JSAny(
            &raw mut var_pattern,
            pattern,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_pattern = rt::guard(&raw mut var_pattern);
        let mut var_new_target = rt::room!(TypedCodeAssemblerVariable_JSAny);
        TypedCodeAssemblerVariable_JSAny::ctor_TNode_JSAny(
            &raw mut var_new_target,
            new_target,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_new_target = rt::guard(&raw mut var_new_target);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let regexp_function =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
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
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode_Object::new_JSAny(new_target),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f54b.p() }),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut var_new_target,
                TNode_JSAny::new_JSFunction(regexp_function),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(pattern_is_regexp),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode_Object::new_JSAny(flags),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1a57.p() }),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            let value = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base,
                context,
                pattern,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_Object(value),
                    TNode_0ae0::new_JSFunction(regexp_function),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_882b2.p() }),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Object::new_JSAny(pattern),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(&raw mut next);
            let mut if_patternisfastregexp = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_patternisfastregexp,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_patternisfastregexp = rt::guard(&raw mut if_patternisfastregexp);
            let mut if_patternisslowregexp = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_patternisslowregexp,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_patternisslowregexp = rt::guard(&raw mut if_patternisslowregexp);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_JSAny(pattern),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSRegExp(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        pattern,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                &raw mut if_patternisfastregexp,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(pattern_is_regexp),
                &raw mut if_patternisslowregexp,
                &raw mut next,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_patternisfastregexp);
            let data = RegExpBuiltinsAssembler::LoadRegExpDataFromObject(
                this as *mut RegExpBuiltinsAssembler,
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    pattern,
                    rt::EMPTY.as_ptr(),
                )),
                offset_of!(JSRegExp, data_) as i32,
            );
            let source = TNode_JSAny::new_String_(CodeStubAssembler::LoadObjectField_String_(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_RegExpData(data),
                offset_of!(RegExpData, original_source_) as i32,
            ));
            TypedCodeAssemblerVariable_JSAny::op_assign(&raw mut var_pattern, source);
            {
                let mut inner_next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut inner_next,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _inner_next = rt::guard(&raw mut inner_next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                        &raw mut (*this).base.base,
                        TNode_Object::new_JSAny(flags),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_507b9.p(),
                        }),
                    )),
                    &raw mut inner_next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_JSAny::op_assign(
                    &raw mut var_flags,
                    TNode_JSAny::new_String_(RegExpBuiltinsAssembler::FlagsGetter(
                        this as *mut RegExpBuiltinsAssembler,
                        context,
                        pattern,
                        true,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut inner_next);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut inner_next);
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_patternisslowregexp);
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut var_pattern,
                CodeStubAssembler::GetProperty(
                    &raw mut (*this).base.base,
                    context,
                    pattern,
                    Handle_Name::new_InternalizedString(FactoryBase_Factory::source_string(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                ),
            );
            {
                let mut inner_next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut inner_next,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _inner_next_2 = rt::guard(&raw mut inner_next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                        &raw mut (*this).base.base,
                        TNode_Object::new_JSAny(flags),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_679f1.p(),
                        }),
                    )),
                    &raw mut inner_next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_JSAny::op_assign(
                    &raw mut var_flags,
                    CodeStubAssembler::GetProperty(
                        &raw mut (*this).base.base,
                        context,
                        pattern,
                        Handle_Name::new_InternalizedString(FactoryBase_Factory::flags_string(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut inner_next);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut inner_next);
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let mut var_regexp = rt::room!(TypedCodeAssemblerVariable_JSRegExp);
        TypedCodeAssemblerVariable_JSRegExp::ctor(&raw mut var_regexp, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_regexp = rt::guard(&raw mut var_regexp);
        {
            let mut allocate_jsregexp = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut allocate_jsregexp,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _allocate_jsregexp = rt::guard(&raw mut allocate_jsregexp);
            let mut allocate_generic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut allocate_generic,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _allocate_generic = rt::guard(&raw mut allocate_generic);
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_3 = rt::guard(&raw mut next);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_JSAny(TypedCodeAssemblerVariable_JSAny::value(&raw const var_new_target)),
                    TNode_0ae0::new_JSFunction(regexp_function),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5119.p() }),
                )),
                &raw mut allocate_jsregexp,
                &raw mut allocate_generic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut allocate_jsregexp);
            let initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, regexp_function),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable_JSRegExp::op_assign(
                &raw mut var_regexp,
                CodeAssembler_CheckedNode_JSObject_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_JSObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::AllocateJSObjectFromMap(
                        &raw mut (*this).base.base,
                        initial_map,
                        optional_TNode_HeapObject::new_nullopt_t(nullopt),
                        optional_TNode_FixedArray::new_nullopt_t(nullopt),
                        Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                        CodeStubAssembler::kNoSlackTracking,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut allocate_generic);
            {
                let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
                ConstructorBuiltinsAssembler::ctor(
                    &raw mut constructor_assembler,
                    CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler),
                );
                let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
                TypedCodeAssemblerVariable_JSRegExp::op_assign(
                    &raw mut var_regexp,
                    CodeAssembler_CheckedNode_JSObject_1::to_TNode_JSRegExp_JSRegExp(
                        &mut CodeAssembler::Cast_JSObject(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            ConstructorBuiltinsAssembler::FastNewObject(
                                &raw mut constructor_assembler,
                                context,
                                regexp_function,
                                CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSReceiver_JSReceiver(
                                    &mut CodeAssembler::Cast_JSAny(
                                        &raw mut (*this).base.base.base_CodeAssembler,
                                        TypedCodeAssemblerVariable_JSAny::value(&raw const var_new_target),
                                        rt::EMPTY.as_ptr(),
                                    ),
                                ),
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        // Clear data field, as a GC can be triggered before it is initialized with a
        // correct trusted pointer handle.
        CodeStubAssembler::ClearTrustedPointerField(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSRegExp(TypedCodeAssemblerVariable_JSRegExp::value(&raw const var_regexp)),
            offset_of!(JSRegExp, data_) as i32,
        );
        let result = RegExpBuiltinsAssembler::RegExpInitialize(
            this as *mut RegExpBuiltinsAssembler,
            context,
            TypedCodeAssemblerVariable_JSRegExp::value(&raw const var_regexp),
            TNode_Object::new_JSAny(TypedCodeAssemblerVariable_JSAny::value(&raw const var_pattern)),
            TNode_Object::new_JSAny(TypedCodeAssemblerVariable_JSAny::value(&raw const var_flags)),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn RegExpPrototypeCompile(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(RegExpPrototypeCompileAssembler);
        RegExpPrototypeCompileAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RegExpPrototypeCompile".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1692,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::RegExpPrototypeCompile);
        RegExpPrototypeCompileAssembler::GenerateRegExpPrototypeCompileImpl(&raw mut assembler);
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
        CodeAssembler::CallRuntime_Object_TNode_Smi(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kIncrementUseCounter,
            TNode_Object::new_Context(context),
            CodeAssembler::SmiConstant_UseCounterFeature(
                &raw mut (*this).base.base.base_CodeAssembler,
                crate::include::v8_isolate::Isolate::kRegExpCompile,
            ),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base,
            context,
            maybe_receiver,
            JS_REG_EXP_TYPE,
            c"RegExp.prototype.compile".as_ptr(),
        );
        let receiver = CodeAssembler_CheckedNode_Object_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            maybe_receiver,
            rt::EMPTY.as_ptr(),
        ));
        let mut var_flags = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_flags,
            maybe_flags,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_flags = rt::guard(&raw mut var_flags);
        let mut var_pattern = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_pattern,
            maybe_pattern,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_pattern = rt::guard(&raw mut var_pattern);
        // Handle a JSRegExp pattern.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(maybe_pattern),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSRegExp(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            maybe_pattern,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            // {maybe_flags} must be undefined in this case, otherwise throw.
            {
                let mut maybe_flags_is_undefined = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut maybe_flags_is_undefined,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _maybe_flags_is_undefined = rt::guard(&raw mut maybe_flags_is_undefined);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                        &raw mut (*this).base.base,
                        maybe_flags,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_0c9c5.p(),
                        }),
                    )),
                    &raw mut maybe_flags_is_undefined,
                    goto_hint::kNone,
                );
                CodeStubAssembler::ThrowTypeError(
                    &raw mut (*this).base.base,
                    context,
                    message_template::kRegExpFlags,
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut maybe_flags_is_undefined);
            }
            let pattern =
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSRegExp_JSRegExp(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    maybe_pattern,
                    rt::EMPTY.as_ptr(),
                ));
            let new_flags = RegExpBuiltinsAssembler::FlagsGetter(
                this as *mut RegExpBuiltinsAssembler,
                context,
                TNode_JSAny::new_JSRegExp(pattern),
                true,
            );
            let data = RegExpBuiltinsAssembler::LoadRegExpDataFromObject(
                this as *mut RegExpBuiltinsAssembler,
                TNode_HeapObject::new_JSRegExp(pattern),
                offset_of!(JSRegExp, data_) as i32,
            );
            let new_pattern = TNode_Object::new_String_(CodeStubAssembler::LoadObjectField_String_(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_RegExpData(data),
                offset_of!(RegExpData, original_source_) as i32,
            ));
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_flags, TNode_Object::new_String_(new_flags));
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_pattern, new_pattern);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let result = RegExpBuiltinsAssembler::RegExpInitialize(
            this as *mut RegExpBuiltinsAssembler,
            context,
            receiver,
            TypedCodeAssemblerVariable_Object::value(&raw const var_pattern),
            TypedCodeAssemblerVariable_Object::value(&raw const var_flags),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }
}

impl RegExpBuiltinsAssembler {
    // Fast-path implementation for flag checks on an unmodified JSRegExp instance.
    pub unsafe fn FastFlagGetter(this: *mut Self, regexp: TNode_JSRegExp, flag: JSRegExp_Flag) -> TNode_BoolT {
        let flags = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSRegExp(regexp),
                offset_of!(JSRegExp, flags_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mask = CodeAssembler::SmiConstant_Flag(&raw mut (*this).base.base_CodeAssembler, flag);
        CodeAssembler::ReinterpretCast_BoolT(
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
        string: TNode_String_,
        index: TNode_Number,
        is_unicode: TNode_BoolT,
        is_fastpath: bool,
    ) -> TNode_Number {
        if is_fastpath {}
        // Default to last_index + 1.
        // TODO(pwong): Consider using TrySmiAdd for the fast path to reduce generated
        // code.
        let index_plus_one = CodeStubAssembler::NumberInc(this as *mut CodeStubAssembler, index);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Number);
        TypedCodeAssemblerVariable_Number::ctor_TNode_Number(
            &raw mut var_result,
            index_plus_one,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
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
            CodeStubAssembler::FastCheck(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsPositiveSmi(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Number(index_plus_one),
                ),
            );
        }
        let mut if_isunicode = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_isunicode,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_isunicode = rt::guard(&raw mut if_isunicode);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(is_unicode),
            &raw mut out,
            goto_hint::kNone,
        );
        // Keep this unconditional (even on the fast path) just to be safe.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsPositiveSmi(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Number(index_plus_one),
            )),
            &raw mut if_isunicode,
            &raw mut out,
            branch_hint::kTrue,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isunicode);
        let string_length = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string)),
        );
        let untagged_plus_one = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
                    &raw mut (*this).base.base_CodeAssembler,
                    index_plus_one,
                    rt::EMPTY.as_ptr(),
                )),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(untagged_plus_one),
                TNode_WordT::new_UintPtrT(string_length),
            )),
            &raw mut out,
            goto_hint::kFallthrough,
        );
        let lead = TNode_Int32T::new_Uint16T(CodeStubAssembler::StringCharCodeAt(
            this as *mut CodeStubAssembler,
            string,
            CodeAssembler::Unsigned(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
                        &raw mut (*this).base.base_CodeAssembler,
                        index,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            ),
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    lead,
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xD800,
                )),
            )),
            &raw mut out,
            goto_hint::kLabel,
        );
        let trail = TNode_Int32T::new_Uint16T(CodeStubAssembler::StringCharCodeAt(
            this as *mut CodeStubAssembler,
            string,
            untagged_plus_one,
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    trail,
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xDC00,
                )),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        // At a surrogate pair, return index + 2.
        let index_plus_two = CodeStubAssembler::NumberInc(this as *mut CodeStubAssembler, index_plus_one);
        TypedCodeAssemblerVariable_Number::op_assign(&raw mut var_result, index_plus_two);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        TypedCodeAssemblerVariable_Number::value(&raw const var_result)
    }
}

impl RegExpMatchAllAssembler {
    // https://tc39.es/ecma262/#sec-createregexpstringiterator
    // CreateRegExpStringIterator ( R, S, global, fullUnicode )
    pub unsafe fn CreateRegExpStringIterator(
        this: *mut Self,
        native_context: TNode_NativeContext,
        regexp: TNode_JSAny,
        string: TNode_String_,
        global: TNode_BoolT,
        full_unicode: TNode_BoolT,
    ) -> TNode_JSAny {
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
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
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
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
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_JSAny(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, iterating_reg_exp_) as i32,
            regexp,
        );
        // 6. Set iterator.[[IteratedString]] to S.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_String_(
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
            CodeAssembler::ReinterpretCast_Int32T(&raw mut (*this).base.base.base_CodeAssembler, global.to_Node_ptr()),
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, BitField_bool_1_1::kShift),
        );
        let unicode_flag = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::ReinterpretCast_Int32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                full_unicode.to_Node_ptr(),
            ),
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, BitField_bool_2_1::kShift),
        );
        let iterator_flags = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            global_flag,
            unicode_flag,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, flags_) as i32,
            CodeStubAssembler::SmiFromInt32(&raw mut (*this).base.base, iterator_flags),
        );
        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_HeapObject(
            &raw mut (*this).base.base.base_CodeAssembler,
            iterator,
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl RegExpBuiltinsAssembler {
    // Generates the fast path for @@split. {regexp} is an unmodified, non-sticky
    // JSRegExp, {string} is a String, and {limit} is a Smi.
    pub unsafe fn RegExpPrototypeSplitBody(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        string: TNode_String_,
        limit: TNode_Smi,
    ) -> TNode_JSArray {
        let int_limit = CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, limit);
        let elements_kind: ElementsKind = PACKED_ELEMENTS;
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut done_no_result_vector = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done_no_result_vector,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_no_result_vector = rt::guard(&raw mut done_no_result_vector);
        let mut return_empty_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_empty_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _return_empty_array = rt::guard(&raw mut return_empty_array);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        // Allocate the results vector. Allocate space for exactly one result,
        // forcing the engine to return after each match. This is necessary due to
        // the specialized AdvanceStringIndex logic below.
        let data = Self::LoadRegExpDataFromObject(
            this,
            TNode_HeapObject::new_JSRegExp(regexp),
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
                TNode_HeapObject::new_String_(string),
            ),
        );
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_cacheable),
                &raw mut next,
                goto_hint::kNone,
            );
            Self::TryRegExpSplitCacheLookup(
                this,
                context,
                regexp,
                data,
                string,
                &raw mut var_result,
                &raw mut done_no_result_vector,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        let capture_count = Self::LoadCaptureCount(this, data);
        let register_count_per_match = Self::RegistersForCaptureCount(this, capture_count);
        let mut result_offsets_vector = TNode_RawPtrT::new();
        let mut result_offsets_vector_is_dynamic = TNode_BoolT::new();
        let mut t_2: pair_TNode_RawPtrT_TNode_BoolT =
            Self::LoadOrAllocateRegExpResultVector(this, register_count_per_match);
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
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            // If the limit is zero, return an empty array.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    limit,
                    Self::SmiZero(this),
                )),
                &raw mut return_empty_array,
                goto_hint::kNone,
            );
            let string_length = CodeStubAssembler::LoadStringLengthAsSmi(this as *mut CodeStubAssembler, string);
            // If passed the empty {string}, return either an empty array or a singleton
            // array depending on whether the {regexp} matches.
            {
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_2 = rt::guard(&raw mut next);
                let mut if_stringisempty = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_stringisempty,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_stringisempty = rt::guard(&raw mut if_stringisempty);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                        this as *mut CodeStubAssembler,
                        string_length,
                        Self::SmiZero(this),
                    )),
                    &raw mut if_stringisempty,
                    &raw mut next,
                    branch_hint::kFalse,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_stringisempty);
                {
                    let num_matches = CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        Self::RegExpExecInternal(
                            this,
                            context,
                            regexp,
                            data,
                            string,
                            TNode_Number::new_Smi(Self::SmiZero(this)),
                            result_offsets_vector,
                            result_offsets_vector_length,
                        ),
                    );
                    let mut if_matched = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_matched,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_matched = rt::guard(&raw mut if_matched);
                    let mut if_not_matched = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_not_matched,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_not_matched = rt::guard(&raw mut if_not_matched);
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(num_matches),
                            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                0,
                            )),
                        )),
                        &raw mut if_not_matched,
                        &raw mut if_matched,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_matched);
                    let last_match_info = CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
                        &mut CodeAssembler::Cast_Object(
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
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_empty_array);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_matched);
                    let length = CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1);
                    let capacity = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1);
                    let allocation_site = optional_TNode_AllocationSite::new(nullopt);
                    let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
                        this as *mut CodeStubAssembler,
                        elements_kind,
                        CodeAssembler_CheckedNode_Context_1::to_TNode_NativeContext_NativeContext(
                            &mut CodeAssembler::Cast_Context(
                                &raw mut (*this).base.base_CodeAssembler,
                                context,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    );
                    TypedCodeAssemblerVariable_JSArray::op_assign(&raw mut var_result, CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__909cd(this as *mut CodeStubAssembler, elements_kind, array_map, capacity, length, allocation_site, Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone)));
                    let fixed_array = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                        &mut CodeAssembler::Cast_FixedArrayBase(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeStubAssembler::LoadElements(
                                this as *mut CodeStubAssembler,
                                TNode_JSObject::new_JSArray(TypedCodeAssemblerVariable_JSArray::value(
                                    &raw const var_result,
                                )),
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_Object(
                        this as *mut CodeStubAssembler,
                        fixed_array,
                        0,
                        TNode_Object::new_String_(string),
                        UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            let mut array = rt::room!(GrowableFixedArray);
            GrowableFixedArray::ctor(&raw mut array, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
            let _array = rt::guard(&raw mut array);
            let mut var_last_matched_until = rt::room!(TypedCodeAssemblerVariable_Smi);
            TypedCodeAssemblerVariable_Smi::ctor_TNode_Smi(
                &raw mut var_last_matched_until,
                Self::SmiZero(this),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_last_matched_until = rt::guard(&raw mut var_last_matched_until);
            let mut var_next_search_from = rt::room!(TypedCodeAssemblerVariable_Smi);
            TypedCodeAssemblerVariable_Smi::ctor_TNode_Smi(
                &raw mut var_next_search_from,
                Self::SmiZero(this),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_next_search_from = rt::guard(&raw mut var_next_search_from);
            let mut var_did_match = rt::room!(TypedCodeAssemblerVariable_BoolT);
            TypedCodeAssemblerVariable_BoolT::ctor_TNode_BoolT(
                &raw mut var_did_match,
                CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base_CodeAssembler),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_did_match = rt::guard(&raw mut var_did_match);
            let mut loop_ = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                &raw mut loop_,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        GrowableFixedArray::var_array(&raw mut array) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(&raw mut array) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(&raw mut array) as *mut CodeAssemblerVariable,
                        &raw mut var_last_matched_until as *mut CodeAssemblerVariable,
                        &raw mut var_next_search_from as *mut CodeAssemblerVariable,
                        &raw mut var_did_match as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 6]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 6,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(&raw mut loop_);
            let mut push_suffix_and_out = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut push_suffix_and_out,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _push_suffix_and_out = rt::guard(&raw mut push_suffix_and_out);
            let mut out = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut out,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _out = rt::guard(&raw mut out);
            let mut out_cacheable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut out_cacheable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _out_cacheable = rt::guard(&raw mut out_cacheable);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
            let next_search_from = TypedCodeAssemblerVariable_Smi::value(&raw const var_next_search_from);
            let last_matched_until = TypedCodeAssemblerVariable_Smi::value(&raw const var_last_matched_until);
            // We're done if we've reached the end of the string.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    next_search_from,
                    string_length,
                )),
                &raw mut push_suffix_and_out,
                goto_hint::kNone,
            );
            let num_matches = CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                Self::RegExpExecInternal(
                    this,
                    context,
                    regexp,
                    data,
                    string,
                    TNode_Number::new_Smi(next_search_from),
                    result_offsets_vector,
                    result_offsets_vector_length,
                ),
            );
            // We're done if no match was found.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(num_matches),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut push_suffix_and_out,
                goto_hint::kNone,
            );
            let match_from_int32 = CodeAssembler::UncheckedCast_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_Node_ptr(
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
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    match_from,
                    string_length,
                )),
                &raw mut push_suffix_and_out,
                goto_hint::kNone,
            );
            let mut match_info = CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
                &mut CodeAssembler::Cast_Object(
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
            TypedCodeAssemblerVariable_BoolT::op_assign(
                &raw mut var_did_match,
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
                let mut next = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_3 = rt::guard(&raw mut next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                        this as *mut CodeStubAssembler,
                        match_to,
                        next_search_from,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                        this as *mut CodeStubAssembler,
                        match_to,
                        last_matched_until,
                    )),
                    &raw mut next,
                    goto_hint::kNone,
                );
                let is_unicode = CodeAssembler::Word32Or(
                    &raw mut (*this).base.base_CodeAssembler,
                    Self::FastFlagGetter(this, regexp, JSRegExp::kUnicode),
                    Self::FastFlagGetter(this, regexp, JSRegExp::kUnicodeSets),
                );
                let new_next_search_from =
                    Self::AdvanceStringIndex(this, string, TNode_Number::new_Smi(next_search_from), is_unicode, true);
                TypedCodeAssemblerVariable_Smi::op_assign(
                    &raw mut var_next_search_from,
                    CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
                        &raw mut (*this).base.base_CodeAssembler,
                        new_next_search_from,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
            }
            // A valid match was found, add the new substring to the array.
            let from = last_matched_until;
            let to = match_from;
            GrowableFixedArray::Push(
                &raw mut array,
                CodeAssembler::CallBuiltin_Object_e1a4(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::SubString,
                    TNode_Object::new_Context(context),
                    string,
                    from,
                    to,
                ),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(GrowableFixedArray::length(&raw const array)),
                    TNode_WordT::new_IntPtrT(int_limit),
                )),
                &raw mut out,
                goto_hint::kNone,
            );
            // Add all captures to the array.
            {
                let int_num_registers =
                    CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, register_count_per_match);
                let mut var_reg = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                    &raw mut var_reg,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_reg = rt::guard(&raw mut var_reg);
                let mut nested_loop = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                    &raw mut nested_loop,
                    &raw mut (*this).base.base_CodeAssembler,
                    initializer_list_CodeAssemblerVariable_ptr {
                        __begin_: &[
                            GrowableFixedArray::var_array(&raw mut array) as *mut CodeAssemblerVariable,
                            GrowableFixedArray::var_length(&raw mut array) as *mut CodeAssemblerVariable,
                            GrowableFixedArray::var_capacity(&raw mut array) as *mut CodeAssemblerVariable,
                            &raw mut var_reg as *mut CodeAssemblerVariable,
                        ] as *const [*mut CodeAssemblerVariable; 4]
                            as *const *mut CodeAssemblerVariable,
                        __size_: 4,
                    },
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _nested_loop = rt::guard(&raw mut nested_loop);
                let mut nested_loop_out = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut nested_loop_out,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _nested_loop_out = rt::guard(&raw mut nested_loop_out);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_reg)),
                        TNode_WordT::new_IntPtrT(int_num_registers),
                    )),
                    &raw mut nested_loop,
                    &raw mut nested_loop_out,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut nested_loop);
                {
                    let reg = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_reg);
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
                    let mut select_capture = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut select_capture,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _select_capture = rt::guard(&raw mut select_capture);
                    let mut select_undefined = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut select_undefined,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _select_undefined = rt::guard(&raw mut select_undefined);
                    let mut store_value = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut store_value,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _store_value = rt::guard(&raw mut store_value);
                    let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
                    TypedCodeAssemblerVariable_Object::ctor(
                        &raw mut var_value,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_value = rt::guard(&raw mut var_value);
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                            this as *mut CodeStubAssembler,
                            to,
                            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, -1),
                        )),
                        &raw mut select_undefined,
                        &raw mut select_capture,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut select_capture);
                    TypedCodeAssemblerVariable_Object::op_assign(
                        &raw mut var_value,
                        CodeAssembler::CallBuiltin_Object_e1a4(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::SubString,
                            TNode_Object::new_Context(context),
                            string,
                            from,
                            to,
                        ),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut store_value);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut select_undefined);
                    TypedCodeAssemblerVariable_Object::op_assign(
                        &raw mut var_value,
                        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut store_value);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut store_value);
                    GrowableFixedArray::Push(
                        &raw mut array,
                        TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                    );
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(GrowableFixedArray::length(&raw const array)),
                            TNode_WordT::new_IntPtrT(int_limit),
                        )),
                        &raw mut out,
                        goto_hint::kNone,
                    );
                    let new_reg = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        reg,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                    );
                    TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut var_reg, new_reg);
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode_WordT::new_IntPtrT(new_reg),
                            TNode_WordT::new_IntPtrT(int_num_registers),
                        )),
                        &raw mut nested_loop,
                        &raw mut nested_loop_out,
                        branch_hint::kNone,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut nested_loop_out);
            }
            TypedCodeAssemblerVariable_Smi::op_assign(&raw mut var_last_matched_until, match_to);
            TypedCodeAssemblerVariable_Smi::op_assign(&raw mut var_next_search_from, match_to);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut push_suffix_and_out);
            let from = TypedCodeAssemblerVariable_Smi::value(&raw const var_last_matched_until);
            let to = string_length;
            GrowableFixedArray::Push(
                &raw mut array,
                CodeAssembler::CallBuiltin_Object_e1a4(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::SubString,
                    TNode_Object::new_Context(context),
                    string,
                    from,
                    to,
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_cacheable),
                &raw mut out_cacheable,
                &raw mut out,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out_cacheable);
            TypedCodeAssemblerVariable_JSArray::op_assign(
                &raw mut var_result,
                GrowableFixedArray::ToJSArray(&raw mut array, context),
            );
            // Snapshot rather than reconstruct which match was the last one: the
            // final match may contribute no element, e.g. one at the end of the
            // subject.
            let last_match_cache = Self::SnapshotLastMatchInfo(
                this,
                context,
                TypedCodeAssemblerVariable_BoolT::value(&raw const var_did_match),
            );
            let function = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::re_split_cache_enter(),
            );
            let isolate_ptr = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::isolate_address(),
            );
            CodeAssembler::CallCFunction_60e9(
                &raw mut (*this).base.base_CodeAssembler,
                function.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
                make_pair_MachineType_TNode_String__ref(MachineType::AnyTagged(), string),
                make_pair_MachineType_TNode_JSRegExp_ref(MachineType::AnyTagged(), regexp),
                make_pair_MachineType_TNode_JSArray(
                    MachineType::AnyTagged(),
                    TypedCodeAssemblerVariable_JSArray::value(&raw const var_result),
                ),
                make_pair_MachineType_TNode_FixedArray_ref(MachineType::AnyTagged(), last_match_cache),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
            TypedCodeAssemblerVariable_JSArray::op_assign(
                &raw mut var_result,
                GrowableFixedArray::ToJSArray(&raw mut array, context),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_empty_array);
            let length = Self::SmiZero(this);
            let capacity = Self::IntPtrZero(this);
            let allocation_site = optional_TNode_AllocationSite::new(nullopt);
            let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
                this as *mut CodeStubAssembler,
                elements_kind,
                CodeAssembler_CheckedNode_Context_1::to_TNode_NativeContext_NativeContext(
                    &mut CodeAssembler::Cast_Context(
                        &raw mut (*this).base.base_CodeAssembler,
                        context,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable_JSArray::op_assign(
                &raw mut var_result,
                CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__909cd(
                    this as *mut CodeStubAssembler,
                    elements_kind,
                    array_map,
                    capacity,
                    length,
                    allocation_site,
                    Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done_no_result_vector);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_no_result_vector);
        TypedCodeAssemblerVariable_JSArray::value(&raw const var_result)
    }

    pub unsafe fn RegExpExecInternal_Batched(
        this: *mut Self,
        context: TNode_Context,
        regexp: TNode_JSRegExp,
        subject: TNode_String_,
        data: TNode_RegExpData,
        merge_vars: *const ZoneVector_CodeAssemblerVariable_ptr,
        once_per_batch: *mut __Cr_function_fn_dc6de,
        once_per_match: *mut __Cr_function_fn_0e5cf,
    ) -> TNode_IntPtrT {
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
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
        let mut result_offsets_vector = TNode_RawPtrT::new();
        let mut result_offsets_vector_is_dynamic = TNode_BoolT::new();
        let mut t_2: pair_TNode_RawPtrT_TNode_BoolT =
            Self::LoadOrAllocateRegExpResultVector(this, result_offsets_vector_length);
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
        let mut var_last_match_offsets_vector = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_last_match_offsets_vector,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_match_offsets_vector = rt::guard(&raw mut var_last_match_offsets_vector);
        let mut var_start_of_last_match = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor_TNode_Int32T(
            &raw mut var_start_of_last_match,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_start_of_last_match = rt::guard(&raw mut var_start_of_last_match);
        let mut var_last_index = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor_TNode_Int32T(
            &raw mut var_last_index,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_index = rt::guard(&raw mut var_last_index);
        Self::FastStoreLastIndex(this, regexp, CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0));
        let max_matches_in_batch = CodeAssembler::IntPtrDiv(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, result_offsets_vector_length),
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, register_count_per_match),
        );
        let mut var_num_matches_in_batch = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_num_matches_in_batch,
            max_matches_in_batch,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_num_matches_in_batch = rt::guard(&raw mut var_num_matches_in_batch);
        let mut var_num_matches = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_num_matches,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_num_matches = rt::guard(&raw mut var_num_matches);
        // Loop over multiple batch executions:
        let mut outer_loop_merge_vars =
            ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        &raw mut var_num_matches_in_batch as *mut CodeAssemblerVariable,
                        &raw mut var_num_matches as *mut CodeAssemblerVariable,
                        &raw mut var_last_index as *mut CodeAssemblerVariable,
                        &raw mut var_start_of_last_match as *mut CodeAssemblerVariable,
                        &raw mut var_last_match_offsets_vector as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 5]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 5,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
        ZoneVector_CodeAssemblerVariable_ptr::insert_ffd5(
            &raw mut outer_loop_merge_vars,
            ZoneVector_CodeAssemblerVariable_ptr::end(&raw mut outer_loop_merge_vars),
            ZoneVector_CodeAssemblerVariable_ptr::begin(merge_vars),
            ZoneVector_CodeAssemblerVariable_ptr::end_const(merge_vars),
        );
        let mut outer_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
            &raw mut outer_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw const outer_loop_merge_vars,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _outer_loop = rt::guard(&raw mut outer_loop);
        let mut outer_loop_exit = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut outer_loop_exit,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _outer_loop_exit = rt::guard(&raw mut outer_loop_exit);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut outer_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut outer_loop);
        {
            // Loop condition:
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                        &raw const var_num_matches_in_batch,
                    )),
                    TNode_WordT::new_IntPtrT(max_matches_in_batch),
                )),
                &raw mut outer_loop_exit,
                goto_hint::kNone,
            );
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_num_matches_in_batch,
                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    Self::RegExpExecInternal(
                        this,
                        context,
                        regexp,
                        data,
                        subject,
                        TNode_Number::new_Smi(CodeStubAssembler::SmiFromInt32(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable_Int32T::value(&raw const var_last_index),
                        )),
                        result_offsets_vector,
                        CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                    ),
                ),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                        &raw const var_num_matches_in_batch,
                    )),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                &raw mut outer_loop_exit,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_num_matches,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_num_matches),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_num_matches_in_batch),
                ),
            );
            // At least one match was found. Construct the result array.
            //
            // Loop over the current batch of results:
            {
                __Cr_function_fn_dc6de::call(
                    once_per_batch,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_num_matches_in_batch),
                );
                let register_count_per_match_intptr =
                    CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, register_count_per_match);
                let mut inner_loop_merge_vars =
                    ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                        initializer_list_CodeAssemblerVariable_ptr {
                            __begin_: &[
                                &raw mut var_last_index as *mut CodeAssemblerVariable,
                                &raw mut var_start_of_last_match as *mut CodeAssemblerVariable,
                                &raw mut var_last_match_offsets_vector as *mut CodeAssemblerVariable,
                            ] as *const [*mut CodeAssemblerVariable; 3]
                                as *const *mut CodeAssemblerVariable,
                            __size_: 3,
                        },
                        CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
                    );
                ZoneVector_CodeAssemblerVariable_ptr::insert_ffd5(
                    &raw mut inner_loop_merge_vars,
                    ZoneVector_CodeAssemblerVariable_ptr::end(&raw mut inner_loop_merge_vars),
                    ZoneVector_CodeAssemblerVariable_ptr::begin(merge_vars),
                    ZoneVector_CodeAssemblerVariable_ptr::end_const(merge_vars),
                );
                // Has to be IntPtrT for BuildFastLoop.
                let inner_loop_start = CodeAssembler::UncheckedCast_IntPtrT_RawPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    result_offsets_vector,
                );
                let inner_loop_increment = CodeAssembler::WordShl_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    register_count_per_match_intptr,
                    TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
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
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_num_matches_in_batch),
                    ),
                );
                let mut var_inner_loop_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(
                    &raw mut var_inner_loop_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_inner_loop_index = rt::guard(&raw mut var_inner_loop_index);
                {
                    rt::large_temp!(t_3, __Cr_function_fn_dc6de);
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_8f9a0(
                        t_3.p(),
                        RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda {
                            this_: this,
                            once_per_match,
                            var_last_match_offsets_vector: &raw mut var_last_match_offsets_vector,
                            var_start_of_last_match: &raw mut var_start_of_last_match,
                            var_last_index: &raw mut var_last_index,
                        },
                    );
                    CodeStubAssembler::internal_BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TypedC_77ce4(this as *mut CodeStubAssembler, &raw const inner_loop_merge_vars, &raw mut var_inner_loop_index, inner_loop_start, inner_loop_end, t_3.live(), inner_loop_increment, CodeStubAssembler::kLoopUnrolling, code_stub_assembler_index_advance_mode::kPost, code_stub_assembler_index_advance_direction::kUp);
                }
            }
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(TypedCodeAssemblerVariable_Int32T::value(
                        &raw const var_start_of_last_match,
                    )),
                    TNode_Word32T::new_Int32T(TypedCodeAssemblerVariable_Int32T::value(&raw const var_last_index)),
                )),
                &raw mut outer_loop,
                goto_hint::kLabel,
            );
            // For zero-length matches we need to run AdvanceStringIndex.
            TypedCodeAssemblerVariable_Int32T::op_assign(
                &raw mut var_last_index,
                CodeStubAssembler::SmiToInt32(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
                        &raw mut (*this).base.base_CodeAssembler,
                        Self::AdvanceStringIndex(
                            this,
                            subject,
                            TNode_Number::new_Smi(CodeStubAssembler::SmiFromInt32(
                                this as *mut CodeStubAssembler,
                                TypedCodeAssemblerVariable_Int32T::value(&raw const var_last_index),
                            )),
                            is_unicode,
                            true,
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut outer_loop);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut outer_loop_exit);
        // If there were no matches, just return.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_num_matches)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        let last_match_info = CodeAssembler_CheckedNode_Object_1::to_TNode_RegExpMatchInfo_RegExpMatchInfo(
            &mut CodeAssembler::Cast_Object(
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
            subject,
            TNode_RawPtrT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                &raw const var_last_match_offsets_vector,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_num_matches)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub once_per_match: *mut __Cr_function_fn_0e5cf,
    pub var_last_match_offsets_vector: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub var_start_of_last_match: *mut TypedCodeAssemblerVariable_Int32T,
    pub var_last_index: *mut TypedCodeAssemblerVariable_Int32T,
}

impl RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current_match_offsets_vector: TNode_IntPtrT) {
        let start = CodeAssembler::UncheckedCast_Int32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                MachineType::Int32(),
                current_match_offsets_vector.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0).to_Node_ptr(),
            ),
        );
        let end = CodeAssembler::UncheckedCast_Int32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                MachineType::Int32(),
                current_match_offsets_vector.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, kInt32Size as isize)
                    .to_Node_ptr(),
            ),
        );
        __Cr_function_fn_0e5cf::call(
            (*this).once_per_match,
            CodeAssembler::UncheckedCast_RawPtrT_IntPtrT(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                current_match_offsets_vector,
            ),
            start,
            end,
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            (*this).var_last_match_offsets_vector,
            current_match_offsets_vector,
        );
        TypedCodeAssemblerVariable_Int32T::op_assign((*this).var_start_of_last_match, start);
        TypedCodeAssemblerVariable_Int32T::op_assign((*this).var_last_index, end);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn RegExpMatchGlobal(
        this: *mut Self,
        mut context: TNode_Context,
        regexp: TNode_JSRegExp,
        mut subject: TNode_String_,
        data: TNode_RegExpData,
    ) -> TNode_Union_Null_JSArray {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Union_Null_JSArray);
        TypedCodeAssemblerVariable_Union_Null_JSArray::ctor(
            &raw mut var_result,
            TNode_Union_Null_JSArray::new_ReadOnly_Null(CodeStubAssembler::NullConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let mut array = rt::room!(GrowableFixedArray);
        GrowableFixedArray::ctor(&raw mut array, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _array = rt::guard(&raw mut array);
        let merge_vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    GrowableFixedArray::var_array(&raw mut array) as *mut CodeAssemblerVariable,
                    GrowableFixedArray::var_length(&raw mut array) as *mut CodeAssemblerVariable,
                    GrowableFixedArray::var_capacity(&raw mut array) as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 3]
                    as *const *mut CodeAssemblerVariable,
                __size_: 3,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        let num_matches: TNode_IntPtrT = {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            rt::large_temp!(t_2, __Cr_function_fn_0e5cf);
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
                        RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378 { array: &raw mut array, this_: this },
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
                            array: &raw mut array,
                        },
                    );
                    t_2.live()
                },
            )
        };
        // No matches, return null.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(num_matches),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        // Otherwise create the JSArray.
        TypedCodeAssemblerVariable_Union_Null_JSArray::op_assign(
            &raw mut var_result,
            TNode_Union_Null_JSArray::new_JSArray(GrowableFixedArray::ToJSArray(&raw mut array, context)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        TypedCodeAssemblerVariable_Union_Null_JSArray::value(&raw const var_result)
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
    pub unsafe fn call(this: *const Self, num_matches_in_batch: TNode_IntPtrT) {
        GrowableFixedArray::Reserve(
            (*this).array,
            CodeAssembler::UncheckedCast_IntPtrT_IntPtrT(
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
    pub context: *mut TNode_Context,
    pub subject: *mut TNode_String_,
    pub array: *mut GrowableFixedArray,
}

impl RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        match_offsets: TNode_RawPtrT,
        match_start: TNode_Int32T,
        match_end: TNode_Int32T,
    ) {
        let start = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_start);
        let end = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_end);
        // TODO(jgruber): Consider inlining this or at least reducing the number
        // of redundant checks.
        let matched_string =
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_e1a4(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    builtin::SubString,
                    TNode_Object::new_Context(*(*this).context),
                    *(*this).subject,
                    start,
                    end,
                ),
                rt::EMPTY.as_ptr(),
            ));
        GrowableFixedArray::Push((*this).array, TNode_Object::new_String_(matched_string));
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn AppendStringSlice(
        this: *mut Self,
        context: TNode_Context,
        to_string: TNode_String_,
        from_string: TNode_String_,
        slice_start: TNode_Smi,
        slice_end: TNode_Smi,
    ) -> TNode_String_ {
        let slice = CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_e1a4(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::SubString,
                TNode_Object::new_Context(context),
                from_string,
                slice_start,
                slice_end,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_b753(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::StringAdd_NoMapCheck,
                TNode_Object::new_Context(context),
                to_string,
                slice,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn RegExpReplaceGlobalSimpleString(
        this: *mut Self,
        mut context: TNode_Context,
        regexp: TNode_JSRegExp,
        mut subject: TNode_String_,
        data: TNode_RegExpData,
        mut replace_string: TNode_String_,
    ) -> TNode_String_ {
        let mut replace_string_length =
            CodeStubAssembler::LoadStringLengthAsSmi(this as *mut CodeStubAssembler, replace_string);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_result,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::EmptyStringConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        let mut var_last_match_end = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor_TNode_Smi(
            &raw mut var_last_match_end,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_match_end = rt::guard(&raw mut var_last_match_end);
        let merge_vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_result as *mut CodeAssemblerVariable,
                    &raw mut var_last_match_end as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            rt::large_temp!(t_2, __Cr_function_fn_0e5cf);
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
                            var_result: &raw mut var_result,
                            context: &raw mut context,
                            subject: &raw mut subject,
                            var_last_match_end: &raw mut var_last_match_end,
                            replace_string_length: &raw mut replace_string_length,
                            replace_string: &raw mut replace_string,
                        },
                    );
                    t_2.live()
                },
            )
        };
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            Self::AppendStringSlice(
                this,
                context,
                TypedCodeAssemblerVariable_String_::value(&raw const var_result),
                subject,
                TypedCodeAssemblerVariable_Smi::value(&raw const var_last_match_end),
                CodeStubAssembler::LoadStringLengthAsSmi(this as *mut CodeStubAssembler, subject),
            ),
        );
        TypedCodeAssemblerVariable_String_::value(&raw const var_result)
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
    // Append the slice between this and the previous match.
    pub var_result: *mut TypedCodeAssemblerVariable_String_,
    pub context: *mut TNode_Context,
    pub subject: *mut TNode_String_,
    pub var_last_match_end: *mut TypedCodeAssemblerVariable_Smi,
    pub replace_string_length: *mut TNode_Smi,
    pub replace_string: *mut TNode_String_,
}

impl RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        match_offsets: TNode_RawPtrT,
        match_start: TNode_Int32T,
        match_end: TNode_Int32T,
    ) {
        let start = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_start);
        let end = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_end);
        // Append the slice between this and the previous match.
        TypedCodeAssemblerVariable_String_::op_assign(
            (*this).var_result,
            RegExpBuiltinsAssembler::AppendStringSlice(
                (*this).this_,
                *(*this).context,
                TypedCodeAssemblerVariable_String_::value((*this).var_result),
                *(*this).subject,
                TypedCodeAssemblerVariable_Smi::value((*this).var_last_match_end),
                start,
            ),
        );
        // Append the replace_string.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            CodeAssembler::GotoIf(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).replace_string_length,
                    CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_String_::op_assign(
                (*this).var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Object_b753(
                        &raw mut (*(*this).this_).base.base_CodeAssembler,
                        builtin::StringAdd_NoMapCheck,
                        TNode_Object::new_Context(*(*this).context),
                        TypedCodeAssemblerVariable_String_::value((*this).var_result),
                        *(*this).replace_string,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut next);
        }
        TypedCodeAssemblerVariable_Smi::op_assign((*this).var_last_match_end, end);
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
    pub unsafe fn FastLoadLastIndex(this: *mut Self, regexp: TNode_JSRegExp) -> TNode_Smi {
        CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Self::FastLoadLastIndexBeforeSmiCheck(this, regexp),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn FastFlagGetterGlobal(this: *mut Self, regexp: TNode_JSRegExp) -> TNode_BoolT {
        Self::FastFlagGetter(this, regexp, JSRegExp::kGlobal)
    }

    #[inline]
    pub unsafe fn FastFlagGetterUnicode(this: *mut Self, regexp: TNode_JSRegExp) -> TNode_BoolT {
        Self::FastFlagGetter(this, regexp, JSRegExp::kUnicode)
    }

    #[inline]
    pub unsafe fn FastFlagGetterUnicodeSets(this: *mut Self, regexp: TNode_JSRegExp) -> TNode_BoolT {
        Self::FastFlagGetter(this, regexp, JSRegExp::kUnicodeSets)
    }

    #[inline]
    pub unsafe fn AdvanceStringIndexFast(
        this: *mut Self,
        string: TNode_String_,
        index: TNode_Smi,
        is_unicode: TNode_BoolT,
    ) -> TNode_Smi {
        CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
            &raw mut (*this).base.base_CodeAssembler,
            Self::AdvanceStringIndex(this, string, TNode_Number::new_Smi(index), is_unicode, true),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn AdvanceStringIndexSlow(
        this: *mut Self,
        string: TNode_String_,
        index: TNode_Number,
        is_unicode: TNode_BoolT,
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
