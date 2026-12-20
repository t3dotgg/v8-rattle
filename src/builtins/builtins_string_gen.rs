// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string-gen.cc, src/builtins/builtins-string-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{
    __Cr_function_7c2b3, __Cr_function_fn_12ddf, __Cr_function_fn_8e18e, __Cr_function_fn_b4b16,
    __Cr_function_fn_d0930, __Cr_function_fn_dc6de,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_StringFromCharCode_InterfaceDescriptor, Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices,
    Builtin_StringPrototypeMatchAll_InterfaceDescriptor,
    Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices,
    Builtin_StringPrototypeReplace_InterfaceDescriptor,
    Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices,
    Builtin_StringPrototypeSplit_InterfaceDescriptor,
    Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::builtins_regexp_gen::{RegExpBuiltinsAssembler, RegExpMatchAllAssembler};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_00144, __Cr_source_location___impl_value_007cb,
    __Cr_source_location___impl_value_04ac9, __Cr_source_location___impl_value_125c2,
    __Cr_source_location___impl_value_151ca, __Cr_source_location___impl_value_16473,
    __Cr_source_location___impl_value_17326, __Cr_source_location___impl_value_19aef,
    __Cr_source_location___impl_value_19fb8, __Cr_source_location___impl_value_1b842,
    __Cr_source_location___impl_value_1d76b, __Cr_source_location___impl_value_270f9,
    __Cr_source_location___impl_value_27661, __Cr_source_location___impl_value_2ed6a,
    __Cr_source_location___impl_value_37a6c, __Cr_source_location___impl_value_3d35d,
    __Cr_source_location___impl_value_434c9, __Cr_source_location___impl_value_45161,
    __Cr_source_location___impl_value_5538c, __Cr_source_location___impl_value_59437,
    __Cr_source_location___impl_value_5f9db, __Cr_source_location___impl_value_62376,
    __Cr_source_location___impl_value_62fa5, __Cr_source_location___impl_value_69fd5,
    __Cr_source_location___impl_value_7a9c3, __Cr_source_location___impl_value_7f0f5,
    __Cr_source_location___impl_value_861ae, __Cr_source_location___impl_value_8aa71,
    __Cr_source_location___impl_value_95ded, __Cr_source_location___impl_value_9c3af,
    __Cr_source_location___impl_value_9ee45, __Cr_source_location___impl_value_a16f0,
    __Cr_source_location___impl_value_a3bd7, __Cr_source_location___impl_value_a558e,
    __Cr_source_location___impl_value_a7d8a, __Cr_source_location___impl_value_ae198,
    __Cr_source_location___impl_value_b4f6e, __Cr_source_location___impl_value_b5936,
    __Cr_source_location___impl_value_bac31, __Cr_source_location___impl_value_bc267,
    __Cr_source_location___impl_value_bec61, __Cr_source_location___impl_value_d0dba,
    __Cr_source_location___impl_value_da11e, __Cr_source_location___impl_value_e1a7d,
    __Cr_source_location___impl_value_e2eff, __Cr_source_location___impl_value_e6626,
    __Cr_source_location___impl_value_f5b38, __Cr_source_location___impl_value_fdc40,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_JSArray, PhiMachineRepresentationOf_Smi,
    internal_value_7e54b,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, PrototypeCheckAssembler, PrototypeCheckAssembler_DescriptorIndexNameValue,
    ToDirectStringAssembler, code_stub_assembler_allocation_flag, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CompareNoContextDescriptor, CompareNoContextDescriptor_ParameterIndices, StringAdd_NoMapCheckDescriptor,
    StringAdd_NoMapCheckDescriptor_ParameterIndices, StringAtAsStringDescriptor,
    StringAtAsStringDescriptor_ParameterIndices, StringEqualDescriptor, StringEqualDescriptor_ParameterIndices,
    StringSubstringDescriptor, StringSubstringDescriptor_ParameterIndices, SubStringDescriptor,
    SubStringDescriptor_ParameterIndices, WasmStringAdd_NoMapCheckDescriptor,
    WasmStringAdd_NoMapCheckDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::{
    ElementSizeInBytes, ElementSizeLog2Of, MachineRepresentation, MachineType, machine_representation,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_Number,
    PhiMachineRepresentationOf_Object, PhiMachineRepresentationOf_RawPtrT, PhiMachineRepresentationOf_String_, RawPtrT,
    TNode, TNode_Number, TNode_Union_Smi_Context, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, Word64T, WordT,
    internal_value_39b55,
};
use crate::src::common::globals::{
    UnicodeEncoding, branch_hint, goto_hint, kMaxUInt16, kMaxUInt32, kTaggedSize, unicode_encoding,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    CodeAssembler_CheckedNode_Number_1, CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable,
    check_bounds,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::{
    ElementsKind, ElementsKindToShiftSize, PACKED_ELEMENTS, UINT16_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    kConsStringTag, kExternalStringTag, kInternalizedTag, kIsIndirectStringMask, kIsNotInternalizedMask,
    kOneByteStringTag, kSeqOneByteStringTag, kSeqStringTag, kSeqTwoByteStringTag, kStringEncodingMask,
    kStringRepresentationAndEncodingMask, kStringRepresentationMask, kThinStringTag, kThinStringTagBit,
    kTwoByteStringTag, kUncachedExternalStringMask, kUncachedExternalStringTag,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{False, True, Undefined};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String_, String__Encoding,
    ThinString,
};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl StringBuiltinsAssembler {
    pub unsafe fn DirectStringData(
        this: *mut Self,
        string: TNode<String_>,
        string_instance_type: TNode<Word32T>,
    ) -> TNode<RawPtrT> {
        // Compute the effective offset of the first character.
        rt::local!(var_data, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor::<{ PhiMachineRepresentationOf_RawPtrT }>(
            var_data,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_data = rt::guard(var_data);
        rt::local!(if_sequential, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_sequential = rt::guard(if_sequential);
        rt::local!(if_external, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_external,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_external = rt::guard(if_external);
        rt::local!(if_join, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_join, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_join = rt::guard(if_join);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    string_instance_type,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kStringRepresentationMask as i32,
                    )),
                ),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kSeqStringTag as i32,
                )),
            )),
            if_sequential,
            if_external,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_sequential);
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
            var_data,
            CodeAssembler::RawPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::ReinterpretCast::<RawPtrT>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::BitcastTaggedToWord(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Object>::new_T::<String_>(string),
                    )
                    .to_Node_ptr(),
                ),
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag) as isize,
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_join);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_external);
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
            var_data,
            CodeStubAssembler::LoadExternalStringResourceDataPtr(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<String_, true>>::to_TNode_ExternalString_ExternalString(
                    &mut CodeAssembler::Cast_T::<String_>(
                        &raw mut (*this).base.base_CodeAssembler,
                        string,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_join);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_join);
        TypedCodeAssemblerVariable::<RawPtrT>::value(var_data)
    }

    pub unsafe fn CallSearchStringRaw_const_u8_const_u8(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::search_string_raw_const_u8_const_u8(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_intptr = MachineType::IntPtr();
        let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_pair_MachineType_0b8e::<RawPtrT, IntPtrT, RawPtrT, IntPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, subject_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, subject_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, search_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, search_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn CallSearchStringRaw_const_u8_const_u16(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::search_string_raw_const_u8_const_u16(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_intptr = MachineType::IntPtr();
        let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_pair_MachineType_0b8e::<RawPtrT, IntPtrT, RawPtrT, IntPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, subject_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, subject_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, search_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, search_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn CallSearchStringRaw_const_u16_const_u8(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::search_string_raw_const_u16_const_u8(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_intptr = MachineType::IntPtr();
        let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_pair_MachineType_0b8e::<RawPtrT, IntPtrT, RawPtrT, IntPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, subject_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, subject_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, search_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, search_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn CallSearchStringRaw_const_u16_const_u16(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::search_string_raw_const_u16_const_u16(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_intptr = MachineType::IntPtr();
        let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_pair_MachineType_0b8e::<RawPtrT, IntPtrT, RawPtrT, IntPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_intptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, subject_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, subject_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(type_ptr, search_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, search_length),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(type_intptr, start_position),
            ),
        );
        result
    }

    /// Torque wrapper methods for CallSearchStringRaw for each combination of
    /// search and subject character widths (char8/char16). This is a workaround
    /// for Torque's current lack of support for extern macros with generics.
    pub unsafe fn SearchOneByteStringInTwoByteString(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::CallSearchStringRaw_const_u16_const_u8(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn SearchOneByteStringInOneByteString(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::CallSearchStringRaw_const_u8_const_u8(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn SearchTwoByteStringInTwoByteString(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::CallSearchStringRaw_const_u16_const_u16(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn SearchTwoByteStringInOneByteString(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::CallSearchStringRaw_const_u8_const_u16(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn SearchOneByteInOneByteString(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let subject_start_ptr =
            CodeAssembler::RawPtrAdd(&raw mut (*this).base.base_CodeAssembler, subject_ptr, start_position);
        let search_byte = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint8T>(CodeAssembler::Load_Uint8T(
                &raw mut (*this).base.base_CodeAssembler,
                search_ptr.to_Node_ptr(),
            )),
        );
        let search_length = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                subject_length,
                start_position,
            )),
        );
        let memchr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memchr_function(),
        );
        let result_address = CodeAssembler::UncheckedCast_Node_ptr::<RawPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                memchr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), subject_start_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), search_byte),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), search_length),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<IntPtrT>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<IntPtrT>>);
            CodeStubAssembler::Select::<IntPtrT, { PhiMachineRepresentationOf_IntPtrT }>(
                this as *mut CodeStubAssembler,
                CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<RawPtrT>(result_address),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                ),
                {
                    __Cr_function_7c2b3::<TNode<IntPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_5306d(
                        t_1.p(),
                        StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124 { this_: this },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<IntPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_44855(
                        t_2.p(),
                        StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125 {
                            this_: this,
                            result_address,
                            subject_start_ptr,
                            start_position,
                        },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124 {
    pub this_: *mut StringBuiltinsAssembler,
}

impl StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, -1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125 {
    pub this_: *mut StringBuiltinsAssembler,
    pub result_address: TNode<RawPtrT>,
    pub subject_start_ptr: TNode<RawPtrT>,
    pub start_position: TNode<IntPtrT>,
}

impl StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::RawPtrSub_TNode_RawPtrT(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                (*this).result_address,
                (*this).subject_start_ptr,
            ),
            (*this).start_position,
        )
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn GenerateStringEqual(
        this: *mut Self,
        left: TNode<String_>,
        right: TNode<String_>,
        length: TNode<IntPtrT>,
    ) {
        rt::local!(var_left, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_left,
            left,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_left = rt::guard(var_left);
        rt::local!(var_right, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_right,
            right,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_right = rt::guard(var_right);
        rt::local!(if_equal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_equal, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_equal = rt::guard(if_equal);
        rt::local!(if_notequal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notequal,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notequal = rt::guard(if_notequal);
        rt::local!(if_indirect, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_indirect, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_indirect = rt::guard(if_indirect);
        rt::local!(start, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            start,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _start = rt::guard(start);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, start);
        let lhs = TypedCodeAssemblerVariable::<String_>::value(var_left);
        let rhs = TypedCodeAssemblerVariable::<String_>::value(var_right);
        let lhs_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(lhs),
        );
        let rhs_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(rhs),
        );
        Self::StringEqual_Core(
            this,
            lhs,
            TNode::<Word32T>::new_T::<Uint16T>(lhs_instance_type),
            rhs,
            TNode::<Word32T>::new_T::<Uint16T>(rhs_instance_type),
            length,
            if_equal,
            if_notequal,
            if_indirect,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_indirect);
        {
            rt::local!(restart, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                restart,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _restart = rt::guard(restart);
            // Try to unwrap indirect strings, restart the above attempt on success.
            Self::MaybeDerefIndirectStrings(
                this,
                var_left,
                TNode::<Int32T>::new_T::<Uint16T>(lhs_instance_type),
                var_right,
                TNode::<Int32T>::new_T::<Uint16T>(rhs_instance_type),
                restart,
            );
            CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<String_, String_>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStringEqual,
                TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                lhs,
                rhs,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, restart);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value(
                        var_left,
                    )),
                    TNode::<Union_Smi_Object_aab6>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value(
                        var_right,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_19fb8.p() }),
                )),
                if_equal,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_equal);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notequal);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    pub unsafe fn StringEqual_Core(
        this: *mut Self,
        lhs: TNode<String_>,
        lhs_instance_type: TNode<Word32T>,
        rhs: TNode<String_>,
        rhs_instance_type: TNode<Word32T>,
        length: TNode<IntPtrT>,
        if_equal: *mut CodeAssemblerLabel,
        if_not_equal: *mut CodeAssemblerLabel,
        if_indirect: *mut CodeAssemblerLabel,
    ) {
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = CodeAssembler::Word32Or_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            lhs_instance_type,
            CodeAssembler::Word32Shl_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                rhs_instance_type,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    8,
                )),
            ),
        );
        // Check if both {lhs} and {rhs} are internalized. Since we already know
        // that they're not the same object, they're not equal in that case.
        let kBothInternalizedMask = (kIsNotInternalizedMask | (kIsNotInternalizedMask << 8)) as i32;
        let kBothInternalizedTag = (kInternalizedTag | (kInternalizedTag << 8)) as i32;
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    both_instance_types,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBothInternalizedMask,
                    )),
                ),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothInternalizedTag,
                )),
            )),
            if_not_equal,
            goto_hint::kNone,
        );
        // Check if both {lhs} and {rhs} are direct strings, and that in case of
        // ExternalStrings the data pointer is cached.
        const { assert!(kUncachedExternalStringTag != 0) };
        let kBothDirectStringMask = (kIsIndirectStringMask
            | kUncachedExternalStringMask
            | ((kIsIndirectStringMask | kUncachedExternalStringMask) << 8)) as i32;
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    both_instance_types,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBothDirectStringMask,
                    )),
                ),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_indirect,
            goto_hint::kNone,
        );
        rt::local!(if_skip_fast_case, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_skip_fast_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_skip_fast_case = rt::guard(if_skip_fast_case);
        rt::local!(if_fast_case, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_case = rt::guard(if_fast_case);
        rt::local!(if_oneonebytestring, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_oneonebytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_oneonebytestring = rt::guard(if_oneonebytestring);
        rt::local!(if_twotwobytestring, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_twotwobytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_twotwobytestring = rt::guard(if_twotwobytestring);
        rt::local!(if_onetwobytestring, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_onetwobytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_onetwobytestring = rt::guard(if_onetwobytestring);
        rt::local!(if_twoonebytestring, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_twoonebytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_twoonebytestring = rt::guard(if_twoonebytestring);
        // Dispatch based on the {lhs} and {rhs} string encoding.
        let kBothStringEncodingMask = (kStringEncodingMask | (kStringEncodingMask << 8)) as i32;
        let kBothExternalStringTag = kExternalStringTag as i32 | ((kExternalStringTag as i32) << 8);
        let kOneOneByteStringTag = (kOneByteStringTag | (kOneByteStringTag << 8)) as i32;
        let kTwoTwoByteStringTag = (kTwoByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let kOneTwoByteStringTag = (kOneByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let masked_instance_types = CodeAssembler::Word32And_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            both_instance_types,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kBothStringEncodingMask,
            )),
        );
        let both_are_one_byte = TNode::<Word32T>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            masked_instance_types,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kOneOneByteStringTag,
            )),
        ));
        let both_are_two_byte = TNode::<Word32T>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            masked_instance_types,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kTwoTwoByteStringTag,
            )),
        ));
        // If both strings are not external we know that their payload length is
        // kTagged sized. When they have the same type we can compare in chunks. The
        // padding bytes are set to zero.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(CodeAssembler::Word32And_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                both_instance_types,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothExternalStringTag,
                )),
            )),
            if_skip_fast_case,
            goto_hint::kNone,
        );
        rt::local!(byte_length, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            byte_length,
            length,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _byte_length = rt::guard(byte_length);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(both_are_one_byte),
            if_fast_case,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            byte_length,
            CodeAssembler::WordShl_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(byte_length),
                TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    1,
                )),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(both_are_two_byte),
            if_fast_case,
            if_skip_fast_case,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_case);
        Self::StringEqual_FastLoop(
            this,
            lhs,
            lhs_instance_type,
            rhs,
            rhs_instance_type,
            TypedCodeAssemblerVariable::<IntPtrT>::value(byte_length),
            if_equal,
            if_not_equal,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_skip_fast_case);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(both_are_one_byte),
            if_oneonebytestring,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(both_are_two_byte),
            if_twotwobytestring,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                masked_instance_types,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kOneTwoByteStringTag,
                )),
            )),
            if_onetwobytestring,
            if_twoonebytestring,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_oneonebytestring);
        Self::StringEqual_Loop(
            this,
            lhs,
            lhs_instance_type,
            MachineType::Uint8(),
            rhs,
            rhs_instance_type,
            MachineType::Uint8(),
            length,
            if_equal,
            if_not_equal,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_twotwobytestring);
        Self::StringEqual_Loop(
            this,
            lhs,
            lhs_instance_type,
            MachineType::Uint16(),
            rhs,
            rhs_instance_type,
            MachineType::Uint16(),
            length,
            if_equal,
            if_not_equal,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_onetwobytestring);
        Self::StringEqual_Loop(
            this,
            lhs,
            lhs_instance_type,
            MachineType::Uint8(),
            rhs,
            rhs_instance_type,
            MachineType::Uint16(),
            length,
            if_equal,
            if_not_equal,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_twoonebytestring);
        Self::StringEqual_Loop(
            this,
            lhs,
            lhs_instance_type,
            MachineType::Uint16(),
            rhs,
            rhs_instance_type,
            MachineType::Uint8(),
            length,
            if_equal,
            if_not_equal,
        );
    }

    pub unsafe fn StringEqual_FastLoop(
        this: *mut Self,
        lhs: TNode<String_>,
        lhs_instance_type: TNode<Word32T>,
        rhs: TNode<String_>,
        rhs_instance_type: TNode<Word32T>,
        byte_length: TNode<IntPtrT>,
        if_equal: *mut CodeAssemblerLabel,
        mut if_not_equal: *mut CodeAssemblerLabel,
    ) {
        let lhs_data = Self::DirectStringData(this, lhs, lhs_instance_type);
        let rhs_data = Self::DirectStringData(this, rhs, rhs_instance_type);
        let kChunk = kTaggedSize;
        // Round up the byte_length to `ceiling(length / kChunk) * kChunk`
        let rounded_up_len = CodeAssembler::UncheckedCast::<WordT, IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordAnd(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::UncheckedCast::<IntPtrT, WordT>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        byte_length,
                        CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            kChunk.wrapping_sub(1) as isize,
                        ),
                    ),
                ),
                CodeAssembler::UncheckedCast::<IntPtrT, WordT>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        !kChunk.wrapping_sub(1) as isize,
                    ),
                ),
            ),
        );
        let lhs_end = CodeAssembler::RawPtrAdd(&raw mut (*this).base.base_CodeAssembler, lhs_data, rounded_up_len);
        // Compare strings in chunks of either 4 or 8 bytes, depending on the
        // alignment of allocations.
        rt::local!(rhs_ptr, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor_T::<{ PhiMachineRepresentationOf_RawPtrT }>(
            rhs_ptr,
            rhs_data,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _rhs_ptr = rt::guard(rhs_ptr);
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[rhs_ptr as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        if kChunk == ElementSizeInBytes(machine_representation::kWord64) {
            {
                rt::temp!(t_1, __Cr_function_fn_8e18e);
                __Cr_function_fn_8e18e::__Cr_ctor_Lambda_void_Lambda_647_69635(
                    t_1.p(),
                    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338 {
                        this_: this,
                        rhs_ptr,
                        if_not_equal: &raw mut if_not_equal,
                    },
                );
                CodeStubAssembler::BuildFastLoop_RawPtrT(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    lhs_data,
                    lhs_end,
                    t_1.live(),
                    kChunk,
                    CodeStubAssembler::kLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
        } else {
            {
                rt::temp!(t_2, __Cr_function_fn_8e18e);
                __Cr_function_fn_8e18e::__Cr_ctor_Lambda_void_Lambda_647_0a85c(
                    t_2.p(),
                    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351 {
                        this_: this,
                        rhs_ptr,
                        if_not_equal: &raw mut if_not_equal,
                    },
                );
                CodeStubAssembler::BuildFastLoop_RawPtrT(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    lhs_data,
                    lhs_end,
                    t_2.live(),
                    kChunk,
                    CodeStubAssembler::kLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_equal);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338 {
    pub this_: *mut StringBuiltinsAssembler,
    pub rhs_ptr: *mut TypedCodeAssemblerVariable<RawPtrT>,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        let lhs_value = TNode::<Word64T>::new_T::<Uint64T>(CodeAssembler::Load_Uint64T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            lhs_ptr.to_Node_ptr(),
        ));
        let rhs_value = TNode::<Word64T>::new_T::<Uint64T>(CodeAssembler::Load_Uint64T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TypedCodeAssemblerVariable::<RawPtrT>::value((*this).rhs_ptr).to_Node_ptr(),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word64NotEqual(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                lhs_value,
                rhs_value,
            )),
            *(*this).if_not_equal,
            goto_hint::kNone,
        );
        // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
        // advanced along loop's {var_index}.
        CodeStubAssembler::Increment_RawPtrT((*this).this_ as *mut CodeStubAssembler, (*this).rhs_ptr, 4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351 {
    pub this_: *mut StringBuiltinsAssembler,
    pub rhs_ptr: *mut TypedCodeAssemblerVariable<RawPtrT>,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        let lhs_value = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Load_Uint32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            lhs_ptr.to_Node_ptr(),
        ));
        let rhs_value = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Load_Uint32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TypedCodeAssemblerVariable::<RawPtrT>::value((*this).rhs_ptr).to_Node_ptr(),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                lhs_value,
                rhs_value,
            )),
            *(*this).if_not_equal,
            goto_hint::kNone,
        );
        // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
        // advanced along loop's {var_index}.
        CodeStubAssembler::Increment_RawPtrT((*this).this_ as *mut CodeStubAssembler, (*this).rhs_ptr, 4);
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn StringEqual_Loop(
        this: *mut Self,
        lhs: TNode<String_>,
        lhs_instance_type: TNode<Word32T>,
        mut lhs_type: MachineType,
        rhs: TNode<String_>,
        rhs_instance_type: TNode<Word32T>,
        mut rhs_type: MachineType,
        length: TNode<IntPtrT>,
        if_equal: *mut CodeAssemblerLabel,
        mut if_not_equal: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StringEqual_Loop".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_151ca.p() }),
            ),
        );
        // Compute the effective offset of the first character.
        let lhs_data = Self::DirectStringData(this, lhs, lhs_instance_type);
        let rhs_data = Self::DirectStringData(this, rhs, rhs_instance_type);
        let lhs_end = CodeAssembler::RawPtrAdd(
            &raw mut (*this).base.base_CodeAssembler,
            lhs_data,
            CodeAssembler::WordShl_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                length,
                TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ElementSizeLog2Of(lhs_type.representation()) as isize,
                )),
            ),
        );
        rt::local!(rhs_ptr, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor_T::<{ PhiMachineRepresentationOf_RawPtrT }>(
            rhs_ptr,
            rhs_data,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _rhs_ptr = rt::guard(rhs_ptr);
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[rhs_ptr as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        {
            rt::temp!(t_1, __Cr_function_fn_8e18e);
            __Cr_function_fn_8e18e::__Cr_ctor_Lambda_void_Lambda_647_4e1fc(
                t_1.p(),
                StringBuiltinsAssembler_StringEqual_Loop_Lambda {
                    this_: this,
                    lhs_type: &raw mut lhs_type,
                    rhs_type: &raw mut rhs_type,
                    rhs_ptr,
                    if_not_equal: &raw mut if_not_equal,
                },
            );
            CodeStubAssembler::BuildFastLoop_RawPtrT(
                this as *mut CodeStubAssembler,
                &raw const vars,
                lhs_data,
                lhs_end,
                t_1.live(),
                ElementSizeInBytes(lhs_type.representation()),
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        // All characters are checked and no difference was found, so the strings
        // are equal.
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_equal);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringEqual_Loop_Lambda {
    pub this_: *mut StringBuiltinsAssembler,
    pub lhs_type: *mut MachineType,
    pub rhs_type: *mut MachineType,
    pub rhs_ptr: *mut TypedCodeAssemblerVariable<RawPtrT>,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_StringEqual_Loop_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        let lhs_value = CodeAssembler::UncheckedCast_Node_ptr::<Word32T>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *(*this).lhs_type,
                lhs_ptr.to_Node_ptr(),
            ),
        );
        let rhs_value = CodeAssembler::UncheckedCast_Node_ptr::<Word32T>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *(*this).rhs_type,
                TypedCodeAssemblerVariable::<RawPtrT>::value((*this).rhs_ptr).to_Node_ptr(),
            ),
        );
        // Check if the characters match.
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                lhs_value,
                rhs_value,
            )),
            *(*this).if_not_equal,
            goto_hint::kNone,
        );
        // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
        // advanced along loop's {var_index}.
        CodeStubAssembler::Increment_RawPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).rhs_ptr,
            ElementSizeInBytes((*(*this).rhs_type).representation()),
        );
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn StringFromSingleUTF16EncodedCodePoint(this: *mut Self, codepoint: TNode<Int32T>) -> TNode<String_> {
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(CodeStubAssembler::EmptyStringConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(if_isword16, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_isword16,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_isword16 = rt::guard(if_isword16);
        rt::local!(if_isword32, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_isword32,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_isword32 = rt::guard(if_isword32);
        rt::local!(return_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(return_result);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(codepoint),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0x10000,
                )),
            )),
            if_isword16,
            if_isword32,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isword16);
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(
                this as *mut CodeStubAssembler,
                CodeAssembler::UncheckedCast::<Int32T, Uint16T>(&raw mut (*this).base.base_CodeAssembler, codepoint),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isword32);
        let value = CodeStubAssembler::AllocateSeqTwoByteString(
            this as *mut CodeStubAssembler,
            2,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            machine_representation::kWord32,
            value.to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag) as isize,
            )
            .to_Node_ptr(),
            codepoint.to_Node_ptr(),
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(var_result, value);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_result);
        TypedCodeAssemblerVariable::<String_>::value(var_result)
    }

    pub unsafe fn AllocateConsString(
        this: *mut Self,
        length: TNode<Uint32T>,
        left: TNode<String_>,
        right: TNode<String_>,
    ) -> TNode<String_> {
        // Added string can be a cons string.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Allocating ConsString".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62fa5.p() }),
            ),
        );
        rt::local!(first, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            first,
            left,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _first = rt::guard(first);
        let left_instance_type = TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(left),
        ));
        rt::local!(handle_right, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            handle_right,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _handle_right = rt::guard(handle_right);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(left_instance_type),
                kThinStringTagBit,
            )),
            handle_right,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(
            first,
            CodeStubAssembler::LoadObjectField_String_(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(left),
                offset_of!(ThinString, actual_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, handle_right);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, handle_right);
        rt::local!(second, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            second,
            right,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _second = rt::guard(second);
        let right_instance_type = TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(right),
        ));
        rt::local!(allocate, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(allocate, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _allocate = rt::guard(allocate);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Int32T>(right_instance_type),
                kThinStringTagBit,
            )),
            allocate,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(
            second,
            CodeStubAssembler::LoadObjectField_String_(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(right),
                offset_of!(ThinString, actual_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocate);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, allocate);
        // Determine the resulting ConsString map to use depending on whether
        // any of {left} or {right} has two byte encoding.
        const { assert!(kOneByteStringTag != 0) };
        const { assert!(kTwoByteStringTag == 0) };
        let combined_instance_type = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            left_instance_type,
            right_instance_type,
        );
        let result_map: TNode<Map> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::Select::<Object, { PhiMachineRepresentationOf_Object }>(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(combined_instance_type),
                        kStringEncodingMask,
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_a41ec(
                            t_1.p(),
                            internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233 { this_: this },
                        );
                        t_1.live()
                    },
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_3da16(
                            t_2.p(),
                            internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b { this_: this },
                        );
                        t_2.live()
                    },
                    branch_hint::kNone,
                ),
                rt::EMPTY.as_ptr(),
            ))
        };
        let result = CodeStubAssembler::AllocateInNewSpace(
            this as *mut CodeStubAssembler,
            size_of::<ConsString>() as i32,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(this as *mut CodeStubAssembler, result, result_map);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Uint32T, { internal_value_7e54b }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, base.length_) as i32,
            length,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Int32T, { internal_value_7e54b }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, base.base.raw_hash_field_) as i32,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, Name::kEmptyHashField),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<String_, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, first_) as i32,
            TypedCodeAssemblerVariable::<String_>::value(first),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<String_, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, second_) as i32,
            TypedCodeAssemblerVariable::<String_>::value(second),
        );
        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            result,
            rt::EMPTY.as_ptr(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233 {
    pub this_: *mut StringBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b {
    pub this_: *mut StringBuiltinsAssembler,
}

impl internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Map>> {
        CodeStubAssembler::ConsOneByteStringMapConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

impl internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Map>> {
        CodeStubAssembler::ConsTwoByteStringMapConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn StringAdd(
        this: *mut Self,
        context: TNode_Union_Smi_Context,
        left: TNode<String_>,
        right: TNode<String_>,
    ) -> TNode<String_> {
        rt::local!(result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor::<{ PhiMachineRepresentationOf_String_ }>(
            result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(check_right, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_right,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_right = rt::guard(check_right);
        rt::local!(runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _runtime = rt::guard(runtime);
        rt::local!(cons, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(cons, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _cons = rt::guard(cons);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            done,
            &raw mut (*this).base.base_CodeAssembler,
            result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        let left_length = CodeStubAssembler::LoadStringLengthAsWord32(this as *mut CodeStubAssembler, left);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(left_length),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            check_right,
            goto_hint::kLabel,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(result, right);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_right);
        let right_length = CodeStubAssembler::LoadStringLengthAsWord32(this as *mut CodeStubAssembler, right);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(right_length),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            cons,
            goto_hint::kLabel,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(result, left);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, cons);
        {
            let new_length =
                CodeAssembler::Uint32Add(&raw mut (*this).base.base_CodeAssembler, left_length, right_length);
            // If new length is greater than String::kMaxLength, goto runtime to
            // throw. Note: we also need to invalidate the string length protector, so
            // can't just throw here directly.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(new_length),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        String_::kMaxLength,
                    )),
                )),
                runtime,
                goto_hint::kFallthrough,
            );
            rt::local!(var_left, TypedCodeAssemblerVariable<String_>);
            TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
                var_left,
                left,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_left = rt::guard(var_left);
            rt::local!(var_right, TypedCodeAssemblerVariable<String_>);
            TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
                var_right,
                right,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_right = rt::guard(var_right);
            rt::local!(non_cons, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                non_cons,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_cons = rt::guard(non_cons);
            rt::local!(slow, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _slow = rt::guard(slow);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(new_length),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        ConsString::kMinLength,
                    )),
                )),
                non_cons,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<String_>::op_assign(
                result,
                Self::AllocateConsString(
                    this,
                    new_length,
                    TypedCodeAssemblerVariable::<String_>::value(var_left),
                    TypedCodeAssemblerVariable::<String_>::value(var_right),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, non_cons);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"Full string concatenate".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_da11e.p() }),
                ),
            );
            let left_instance_type = TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value(var_left)),
            ));
            let right_instance_type = TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value(var_right)),
            ));
            // Check if both strings are sequential.
            const { assert!(kSeqStringTag as i32 == 0) };
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32Or_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        left_instance_type,
                        right_instance_type,
                    )),
                    kStringRepresentationMask,
                )),
                slow,
                goto_hint::kNone,
            );
            let word_left_length = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(left_length),
                )),
            );
            let word_right_length = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(right_length),
                )),
            );
            // Allocating the result string below may trigger a GC that internalizes
            // {var_left} or {var_right} in place, turning a sequential string into a
            // ThinString. The copies below read them with their (now stale) sequential
            // layout, so re-check after the allocation and fall back to the runtime
            // (which handles any representation) if either transitioned. {result} is
            // only committed once the check passes, so the bailout leaves it unbound
            // like the other paths to {runtime}.
            let bail_if_not_sequential =
                StringBuiltinsAssembler_StringAdd_Lambda { this_: this, var_left, runtime, var_right };
            rt::local!(two_byte, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                two_byte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _two_byte = rt::guard(two_byte);
            const { assert!(kTwoByteStringTag == 0) };
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        left_instance_type,
                        right_instance_type,
                    )),
                    kStringEncodingMask,
                )),
                two_byte,
                goto_hint::kNone,
            );
            // One-byte sequential string case
            let one_byte_result = TNode::<String_>::new_T::<SeqOneByteString>(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    new_length,
                ),
            );
            StringBuiltinsAssembler_StringAdd_Lambda::call(&raw const bail_if_not_sequential);
            TypedCodeAssemblerVariable::<String_>::op_assign(result, one_byte_result);
            Self::CopyStringCharacters_String_(
                this,
                TypedCodeAssemblerVariable::<String_>::value(var_left),
                TypedCodeAssemblerVariable::<String_>::value(result),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                word_left_length,
                String_::ONE_BYTE_ENCODING,
                String_::ONE_BYTE_ENCODING,
            );
            Self::CopyStringCharacters_String_(
                this,
                TypedCodeAssemblerVariable::<String_>::value(var_right),
                TypedCodeAssemblerVariable::<String_>::value(result),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                word_left_length,
                word_right_length,
                String_::ONE_BYTE_ENCODING,
                String_::ONE_BYTE_ENCODING,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, two_byte);
            {
                // Two-byte sequential string case
                let two_byte_result = TNode::<String_>::new_T::<SeqTwoByteString>(
                    TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        new_length,
                    ),
                );
                StringBuiltinsAssembler_StringAdd_Lambda::call(&raw const bail_if_not_sequential);
                TypedCodeAssemblerVariable::<String_>::op_assign(result, two_byte_result);
                rt::local!(left_two_byte, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    left_two_byte,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _left_two_byte = rt::guard(left_two_byte);
                rt::local!(right_two_byte, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    right_two_byte,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _right_two_byte = rt::guard(right_two_byte);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNotSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(left_instance_type),
                        kStringEncodingMask,
                    )),
                    left_two_byte,
                    goto_hint::kNone,
                );
                // Left is one-byte (right must be two-byte).
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable::<String_>::value(var_left),
                    TypedCodeAssemblerVariable::<String_>::value(result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    String_::ONE_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, right_two_byte);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, left_two_byte);
                // Left is two-byte, right is unknown.
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable::<String_>::value(var_left),
                    TypedCodeAssemblerVariable::<String_>::value(result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    String_::TWO_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNotSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(right_instance_type),
                        kStringEncodingMask,
                    )),
                    right_two_byte,
                    goto_hint::kNone,
                );
                // Left was two-byte, right is one-byte.
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable::<String_>::value(var_right),
                    TypedCodeAssemblerVariable::<String_>::value(result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    word_right_length,
                    String_::ONE_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, right_two_byte);
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable::<String_>::value(var_right),
                    TypedCodeAssemblerVariable::<String_>::value(result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    word_right_length,
                    String_::TWO_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow);
            // Try to unwrap indirect strings, restart the above attempt on success.
            Self::MaybeDerefIndirectStrings(
                this,
                var_left,
                left_instance_type,
                var_right,
                right_instance_type,
                non_cons,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, runtime);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime);
        TypedCodeAssemblerVariable::<String_>::op_assign(
            result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<String_, String_, Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringAdd,
                    TNode::<Object>::new_T::<internal_Union_e13b5<Smi, Context>>(context),
                    left,
                    right,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::<String_>::value(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringAdd_Lambda {
    pub this_: *mut StringBuiltinsAssembler,
    pub var_left: *mut TypedCodeAssemblerVariable<String_>,
    pub runtime: *mut CodeAssemblerLabel,
    pub var_right: *mut TypedCodeAssemblerVariable<String_>,
}

impl StringBuiltinsAssembler_StringAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSequentialString(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value((*this).var_left)),
            )),
            (*this).runtime,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSequentialString(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value((*this).var_right)),
            )),
            (*this).runtime,
            goto_hint::kNone,
        );
    }
}

impl StringBuiltinsAssembler {
    /// Check if |string| is an indirect (thin or flat cons) string type that can
    /// be dereferenced by DerefIndirectString.
    pub unsafe fn BranchIfCanDerefIndirectString(
        this: *mut Self,
        string: TNode<String_>,
        instance_type: TNode<Int32T>,
        can_deref: *mut CodeAssemblerLabel,
        cannot_deref: *mut CodeAssemblerLabel,
    ) {
        let representation = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            instance_type,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kStringRepresentationMask as i32),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(representation),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kThinStringTag as i32,
                )),
            )),
            can_deref,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(representation),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kConsStringTag as i32,
                )),
            )),
            cannot_deref,
            goto_hint::kNone,
        );
        // Cons string.
        let rhs = CodeStubAssembler::LoadObjectField_String_(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(string),
            offset_of!(ConsString, second_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsEmptyString(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<String_>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_434c9.p() }),
            )),
            can_deref,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, cannot_deref);
    }

    /// Allocate an appropriate one- or two-byte ConsString with the first and
    /// second parts specified by |left| and |right|.
    /// Unpack an indirect (thin or flat cons) string type.
    pub unsafe fn DerefIndirectString(
        this: *mut Self,
        var_string: *mut TypedCodeAssemblerVariable<String_>,
        instance_type: TNode<Int32T>,
    ) {
        const { assert!(offset_of!(ThinString, actual_) as i32 == offset_of!(ConsString, first_) as i32) };
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_string,
            CodeStubAssembler::LoadObjectField_String_(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(TypedCodeAssemblerVariable::<String_>::value(var_string)),
                offset_of!(ThinString, actual_) as i32,
            ),
        );
    }

    /// Check if |var_string| has an indirect (thin or flat cons) string type, and
    /// unpack it if so.
    pub unsafe fn MaybeDerefIndirectString(
        this: *mut Self,
        var_string: *mut TypedCodeAssemblerVariable<String_>,
        instance_type: TNode<Int32T>,
        did_deref: *mut CodeAssemblerLabel,
        cannot_deref: *mut CodeAssemblerLabel,
    ) {
        rt::local!(deref, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(deref, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _deref = rt::guard(deref);
        Self::BranchIfCanDerefIndirectString(
            this,
            TypedCodeAssemblerVariable::<String_>::value(var_string),
            instance_type,
            deref,
            cannot_deref,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, deref);
        Self::DerefIndirectString(this, var_string, instance_type);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, did_deref);
    }

    /// Check if |var_left| or |var_right| has an indirect (thin or flat cons)
    /// string type, and unpack it/them if so. Fall through if nothing was done.
    pub unsafe fn MaybeDerefIndirectStrings(
        this: *mut Self,
        var_left: *mut TypedCodeAssemblerVariable<String_>,
        left_instance_type: TNode<Int32T>,
        var_right: *mut TypedCodeAssemblerVariable<String_>,
        right_instance_type: TNode<Int32T>,
        did_something: *mut CodeAssemblerLabel,
    ) {
        rt::local!(did_nothing_left, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            did_nothing_left,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _did_nothing_left = rt::guard(did_nothing_left);
        rt::local!(did_something_left, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            did_something_left,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _did_something_left = rt::guard(did_something_left);
        rt::local!(didnt_do_anything, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            didnt_do_anything,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _didnt_do_anything = rt::guard(didnt_do_anything);
        Self::MaybeDerefIndirectString(this, var_left, left_instance_type, did_something_left, did_nothing_left);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, did_something_left);
        Self::MaybeDerefIndirectString(this, var_right, right_instance_type, did_something, did_something);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, did_nothing_left);
        Self::MaybeDerefIndirectString(this, var_right, right_instance_type, did_something, didnt_do_anything);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, didnt_do_anything);
        // Fall through if neither string was an indirect string.
    }

    pub unsafe fn DerefIndirectString_TNode_String_(
        this: *mut Self,
        string: TNode<String_>,
        instance_type: TNode<Int32T>,
        cannot_deref: *mut CodeAssemblerLabel,
    ) -> TNode<String_> {
        rt::local!(deref, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(deref, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _deref = rt::guard(deref);
        Self::BranchIfCanDerefIndirectString(this, string, instance_type, deref, cannot_deref);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, deref);
        const { assert!(offset_of!(ThinString, actual_) as i32 == offset_of!(ConsString, first_) as i32) };
        CodeStubAssembler::LoadObjectField_String_(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(string),
            offset_of!(ThinString, actual_) as i32,
        )
    }
}

impl Generate {
    pub unsafe fn StringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringAdd_NoMapCheckAssembler);
        StringAdd_NoMapCheckAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringAdd_NoMapCheck".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            711,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringAdd_NoMapCheck);
        StringAdd_NoMapCheckAssembler::GenerateStringAdd_NoMapCheckImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAdd_NoMapCheckAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringAdd_NoMapCheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringAdd_NoMapCheckAssembler) { StringAdd_NoMapCheckAssembler::dtor(this) }
}

impl StringAdd_NoMapCheckAssembler {
    pub unsafe fn GenerateStringAdd_NoMapCheckImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            StringAdd_NoMapCheckDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b842.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            StringAdd_NoMapCheckDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ed6a.p() }),
        );
        let context = Self::UncheckedParameter_Union_Smi_Context(this, StringAdd_NoMapCheckDescriptor::kContext);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(StringBuiltinsAssembler::StringAdd(
                this as *mut StringBuiltinsAssembler,
                context,
                left,
                right,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringAdd_NoMapCheckDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Union_Smi_Context(
        this: *mut Self,
        index: StringAdd_NoMapCheckDescriptor_ParameterIndices,
    ) -> TNode_Union_Smi_Context {
        CodeAssembler::UncheckedParameter::<internal_Union_e13b5<Smi, Context>>(
            &raw mut (*this).base.base.base_CodeAssembler,
            index,
        )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn SubString(state: *mut CodeAssemblerState) {
        rt::local!(assembler, SubStringAssembler);
        SubStringAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SubString".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            720,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::SubString);
        SubStringAssembler::GenerateSubStringImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for SubStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubStringAssembler) { SubStringAssembler::dtor(this) }
}

impl SubStringAssembler {
    pub unsafe fn GenerateSubStringImpl(this: *mut Self) {
        let string = Self::Parameter_String_(
            this,
            SubStringDescriptor::kString,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae198.p() }),
        );
        let from = Self::Parameter_Smi(
            this,
            SubStringDescriptor::kFrom,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b4f6e.p() }),
        );
        let to = Self::Parameter_Smi(
            this,
            SubStringDescriptor::kTo,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17326.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(StringBuiltinsAssembler::SubString(
                this as *mut StringBuiltinsAssembler,
                string,
                CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, from),
                CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, to),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: SubStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: SubStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl StringBuiltinsAssembler {
    pub unsafe fn GenerateSeqStringRelationalComparison_SeqOneByteString_Uint8T(
        this: *mut Self,
        lhs: TNode<String_>,
        rhs: TNode<String_>,
        if_less: *mut CodeAssemblerLabel,
        if_equal: *mut CodeAssemblerLabel,
        if_greater: *mut CodeAssemblerLabel,
    ) {
        let lhs_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, lhs);
        let rhs_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, rhs);
        let length = CodeStubAssembler::IntPtrMin(this as *mut CodeStubAssembler, lhs_length, rhs_length);
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        let kBeginOffset: i32 = 11;
        let begin = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kBeginOffset as isize);
        rt::local!(var_offset, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_offset,
            begin,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_offset = rt::guard(var_offset);
        rt::local!(chunk_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            chunk_loop,
            &raw mut (*this).base.base_CodeAssembler,
            var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _chunk_loop = rt::guard(chunk_loop);
        rt::local!(char_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            char_loop,
            &raw mut (*this).base.base_CodeAssembler,
            var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _char_loop = rt::guard(char_loop);
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(if_done);
        let char_size: i32 = 1;
        let end = CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, begin, length);
        // Unrolled first iteration.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(length),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_done,
            goto_hint::kNone,
        );
        let kChunkSize = kTaggedSize;
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(lhs_chunk),
                    TNode::<Word32T>::new_T::<Uint32T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word64T>::new_T::<Uint64T>(lhs_chunk),
                    TNode::<Word64T>::new_T::<Uint64T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_offset,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                SeqOneByteString::OffsetOfDataStart_SeqOneByteString()
                    .wrapping_sub(kHeapObjectTag)
                    .wrapping_add(kChunkSize) as isize,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, chunk_loop);
        // Try skipping over chunks of kChunkSize identical characters.
        // This depends on padding (between strings' lengths and the actual end
        // of the heap object) being zeroed out.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, chunk_loop);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                TNode::<WordT>::new_T::<IntPtrT>(end),
            )),
            if_done,
            goto_hint::kNone,
        );
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(lhs_chunk),
                    TNode::<Word32T>::new_T::<Uint32T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word64T>::new_T::<Uint64T>(lhs_chunk),
                    TNode::<Word64T>::new_T::<Uint64T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kChunkSize as isize),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, chunk_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, char_loop);
        {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                    TNode::<WordT>::new_T::<IntPtrT>(end),
                )),
                if_done,
                goto_hint::kNone,
            );
            let lhs_char = CodeAssembler::Load_Uint8T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_char = CodeAssembler::Load_Uint8T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            rt::local!(if_charsdiffer, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_charsdiffer,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_charsdiffer = rt::guard(if_charsdiffer);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint8T>(lhs_char),
                    TNode::<Word32T>::new_T::<Uint8T>(rhs_char),
                )),
                if_charsdiffer,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_offset,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, char_size as isize),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, char_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_charsdiffer);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint8T>(lhs_char),
                    TNode::<Word32T>::new_T::<Uint8T>(rhs_char),
                )),
                if_less,
                if_greater,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lhs_length),
                TNode::<WordT>::new_T::<IntPtrT>(rhs_length),
            )),
            if_equal,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lhs_length),
                TNode::<WordT>::new_T::<IntPtrT>(rhs_length),
            )),
            if_less,
            if_greater,
            branch_hint::kNone,
        );
    }

    pub unsafe fn GenerateSeqStringRelationalComparison_SeqTwoByteString_Uint16T(
        this: *mut Self,
        lhs: TNode<String_>,
        rhs: TNode<String_>,
        if_less: *mut CodeAssemblerLabel,
        if_equal: *mut CodeAssemblerLabel,
        if_greater: *mut CodeAssemblerLabel,
    ) {
        let lhs_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, lhs);
        let rhs_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, rhs);
        let length = CodeStubAssembler::IntPtrMin(this as *mut CodeStubAssembler, lhs_length, rhs_length);
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        let kBeginOffset: i32 = 11;
        let begin = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kBeginOffset as isize);
        rt::local!(var_offset, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_offset,
            begin,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_offset = rt::guard(var_offset);
        rt::local!(chunk_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            chunk_loop,
            &raw mut (*this).base.base_CodeAssembler,
            var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _chunk_loop = rt::guard(chunk_loop);
        rt::local!(char_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            char_loop,
            &raw mut (*this).base.base_CodeAssembler,
            var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _char_loop = rt::guard(char_loop);
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(if_done);
        let char_size: i32 = 2;
        let end = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            begin,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, length, length),
        );
        // Unrolled first iteration.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(length),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_done,
            goto_hint::kNone,
        );
        let kChunkSize = kTaggedSize;
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(lhs_chunk),
                    TNode::<Word32T>::new_T::<Uint32T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word64T>::new_T::<Uint64T>(lhs_chunk),
                    TNode::<Word64T>::new_T::<Uint64T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_offset,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString()
                    .wrapping_sub(kHeapObjectTag)
                    .wrapping_add(kChunkSize) as isize,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, chunk_loop);
        // Try skipping over chunks of kChunkSize identical characters.
        // This depends on padding (between strings' lengths and the actual end
        // of the heap object) being zeroed out.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, chunk_loop);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                TNode::<WordT>::new_T::<IntPtrT>(end),
            )),
            if_done,
            goto_hint::kNone,
        );
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(lhs_chunk),
                    TNode::<Word32T>::new_T::<Uint32T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word64T>::new_T::<Uint64T>(lhs_chunk),
                    TNode::<Word64T>::new_T::<Uint64T>(rhs_chunk),
                )),
                char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kChunkSize as isize),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, chunk_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, char_loop);
        {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                    TNode::<WordT>::new_T::<IntPtrT>(end),
                )),
                if_done,
                goto_hint::kNone,
            );
            let lhs_char = CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_char = CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            rt::local!(if_charsdiffer, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_charsdiffer,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_charsdiffer = rt::guard(if_charsdiffer);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint16T>(lhs_char),
                    TNode::<Word32T>::new_T::<Uint16T>(rhs_char),
                )),
                if_charsdiffer,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_offset,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, char_size as isize),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, char_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_charsdiffer);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint16T>(lhs_char),
                    TNode::<Word32T>::new_T::<Uint16T>(rhs_char),
                )),
                if_less,
                if_greater,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lhs_length),
                TNode::<WordT>::new_T::<IntPtrT>(rhs_length),
            )),
            if_equal,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(lhs_length),
                TNode::<WordT>::new_T::<IntPtrT>(rhs_length),
            )),
            if_less,
            if_greater,
            branch_hint::kNone,
        );
    }

    pub unsafe fn GenerateStringRelationalComparison(
        this: *mut Self,
        left: TNode<String_>,
        right: TNode<String_>,
        op: StringBuiltinsAssembler_StringComparison,
    ) {
        rt::local!(var_left, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_left,
            left,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_left = rt::guard(var_left);
        rt::local!(var_right, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_right,
            right,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_right = rt::guard(var_right);
        rt::local!(if_less, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_less, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_less = rt::guard(if_less);
        rt::local!(if_equal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_equal, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_equal = rt::guard(if_equal);
        rt::local!(if_greater, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_greater,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_greater = rt::guard(if_greater);
        rt::local!(restart, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            restart,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _restart = rt::guard(restart);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, restart);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, restart);
        let lhs = TypedCodeAssemblerVariable::<String_>::value(var_left);
        let rhs = TypedCodeAssemblerVariable::<String_>::value(var_right);
        // Fast check to see if {lhs} and {rhs} refer to the same String object.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<String_>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<String_>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_16473.p() }),
            )),
            if_equal,
            goto_hint::kNone,
        );
        // Load instance types of {lhs} and {rhs}.
        let lhs_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(lhs),
        );
        let rhs_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(rhs),
        );
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Int32T>::new_T::<Uint16T>(lhs_instance_type),
            CodeAssembler::Word32Shl_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Int32T>::new_T::<Uint16T>(rhs_instance_type),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 8),
            ),
        );
        // Check that both {lhs} and {rhs} are flat one-byte strings.
        let kBothStringRepresentationAndEncodingMask =
            (kStringRepresentationAndEncodingMask | (kStringRepresentationAndEncodingMask << 8)) as i32;
        let kBothSeqOneByteStringTag = (kSeqOneByteStringTag | (kSeqOneByteStringTag << 8)) as i32;
        let kBothSeqTwoByteStringTag = (kSeqTwoByteStringTag | (kSeqTwoByteStringTag << 8)) as i32;
        rt::local!(if_bothonebyteseqstrings, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_bothonebyteseqstrings,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bothonebyteseqstrings = rt::guard(if_bothonebyteseqstrings);
        rt::local!(if_bothtwobytesseqstrings, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_bothtwobytesseqstrings,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bothtwobytesseqstrings = rt::guard(if_bothtwobytesseqstrings);
        rt::local!(if_notbothseqstrings, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notbothseqstrings,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notbothseqstrings = rt::guard(if_notbothseqstrings);
        let both_string_tags = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            both_instance_types,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kBothStringRepresentationAndEncodingMask,
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(both_string_tags),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothSeqOneByteStringTag,
                )),
            )),
            if_bothonebyteseqstrings,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(both_string_tags),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothSeqTwoByteStringTag,
                )),
            )),
            if_bothtwobytesseqstrings,
            if_notbothseqstrings,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bothonebyteseqstrings);
        Self::GenerateSeqStringRelationalComparison_SeqOneByteString_Uint8T(
            this, lhs, rhs, if_less, if_equal, if_greater,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bothtwobytesseqstrings);
        Self::GenerateSeqStringRelationalComparison_SeqTwoByteString_Uint16T(
            this, lhs, rhs, if_less, if_equal, if_greater,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notbothseqstrings);
        // Try to unwrap indirect strings, restart the above attempt on success.
        Self::MaybeDerefIndirectStrings(
            this,
            var_left,
            TNode::<Int32T>::new_T::<Uint16T>(lhs_instance_type),
            var_right,
            TNode::<Int32T>::new_T::<Uint16T>(rhs_instance_type),
            restart,
        );
        match op {
            string_builtins_assembler_string_comparison::kLessThan => {
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<String_, String_>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringLessThan,
                    TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kLessThanOrEqual => {
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<String_, String_>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringLessThanOrEqual,
                    TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThan => {
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<String_, String_>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringGreaterThan,
                    TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<String_, String_>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringGreaterThanOrEqual,
                    TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_1417::<String_, String_>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringCompare,
                    TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_less);
        match op {
            string_builtins_assembler_string_comparison::kLessThan
            | string_builtins_assembler_string_comparison::kLessThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThan
            | string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        -1,
                    )),
                );
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_equal);
        match op {
            string_builtins_assembler_string_comparison::kLessThan
            | string_builtins_assembler_string_comparison::kGreaterThan => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            string_builtins_assembler_string_comparison::kLessThanOrEqual
            | string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                );
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_greater);
        match op {
            string_builtins_assembler_string_comparison::kLessThan
            | string_builtins_assembler_string_comparison::kLessThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThan
            | string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        1,
                    )),
                );
            }
            _ => {}
        }
    }
}

impl Generate {
    pub unsafe fn StringEqual(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringEqualAssembler);
        StringEqualAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            961,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringEqual);
        StringEqualAssembler::GenerateStringEqualImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringEqualAssembler) { StringEqualAssembler::dtor(this) }
}

impl StringEqualAssembler {
    pub unsafe fn GenerateStringEqualImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            StringEqualDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_861ae.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            StringEqualDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_007cb.p() }),
        );
        let length = Self::UncheckedParameter_IntPtrT(this, StringEqualDescriptor::kLength);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        StringBuiltinsAssembler::GenerateStringEqual(this as *mut StringBuiltinsAssembler, left, right, length);
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringLessThan(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringLessThanAssembler);
        StringLessThanAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringLessThan".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            971,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringLessThan);
        StringLessThanAssembler::GenerateStringLessThanImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLessThanAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringLessThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringLessThanAssembler) { StringLessThanAssembler::dtor(this) }
}

impl StringLessThanAssembler {
    pub unsafe fn GenerateStringLessThanImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3bd7.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5538c.p() }),
        );
        StringBuiltinsAssembler::GenerateStringRelationalComparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            string_builtins_assembler_string_comparison::kLessThan,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringLessThanOrEqual(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringLessThanOrEqualAssembler);
        StringLessThanOrEqualAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringLessThanOrEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            977,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringLessThanOrEqual);
        StringLessThanOrEqualAssembler::GenerateStringLessThanOrEqualImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLessThanOrEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringLessThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringLessThanOrEqualAssembler) { StringLessThanOrEqualAssembler::dtor(this) }
}

impl StringLessThanOrEqualAssembler {
    pub unsafe fn GenerateStringLessThanOrEqualImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7a9c3.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a558e.p() }),
        );
        StringBuiltinsAssembler::GenerateStringRelationalComparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            string_builtins_assembler_string_comparison::kLessThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringGreaterThan(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringGreaterThanAssembler);
        StringGreaterThanAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringGreaterThan".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            984,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringGreaterThan);
        StringGreaterThanAssembler::GenerateStringGreaterThanImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGreaterThanAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringGreaterThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringGreaterThanAssembler) { StringGreaterThanAssembler::dtor(this) }
}

impl StringGreaterThanAssembler {
    pub unsafe fn GenerateStringGreaterThanImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e2eff.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f5b38.p() }),
        );
        StringBuiltinsAssembler::GenerateStringRelationalComparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            string_builtins_assembler_string_comparison::kGreaterThan,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringCompare(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringCompareAssembler);
        StringCompareAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringCompare".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            991,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringCompare);
        StringCompareAssembler::GenerateStringCompareImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCompareAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringCompareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringCompareAssembler) { StringCompareAssembler::dtor(this) }
}

impl StringCompareAssembler {
    pub unsafe fn GenerateStringCompareImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_59437.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37a6c.p() }),
        );
        StringBuiltinsAssembler::GenerateStringRelationalComparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            string_builtins_assembler_string_comparison::kCompare,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringGreaterThanOrEqual(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringGreaterThanOrEqualAssembler);
        StringGreaterThanOrEqualAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringGreaterThanOrEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            997,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringGreaterThanOrEqual);
        StringGreaterThanOrEqualAssembler::GenerateStringGreaterThanOrEqualImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGreaterThanOrEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringGreaterThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringGreaterThanOrEqualAssembler) { StringGreaterThanOrEqualAssembler::dtor(this) }
}

impl StringGreaterThanOrEqualAssembler {
    pub unsafe fn GenerateStringGreaterThanOrEqualImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_125c2.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_270f9.p() }),
        );
        StringBuiltinsAssembler::GenerateStringRelationalComparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            string_builtins_assembler_string_comparison::kGreaterThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    /// Duplicate of string builtins for wasm. The only difference is that these
    /// builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
    /// instrumented to check if they are running on a secondary stack and switch
    /// back to the central stack before calling a runtime function or a JS builtin
    /// if needed.
    pub unsafe fn WasmJSStringEqual(state: *mut CodeAssemblerState) {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        rt::local!(assembler, WasmJSStringEqualAssembler);
        WasmJSStringEqualAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmJSStringEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1010,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmJSStringEqual);
        WasmJSStringEqualAssembler::GenerateWasmJSStringEqualImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSStringEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for WasmJSStringEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSStringEqualAssembler) { WasmJSStringEqualAssembler::dtor(this) }
}

impl WasmJSStringEqualAssembler {
    pub unsafe fn GenerateWasmJSStringEqualImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            StringEqualDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fdc40.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            StringEqualDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_19aef.p() }),
        );
        let length = Self::UncheckedParameter_IntPtrT(this, StringEqualDescriptor::kLength);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        StringBuiltinsAssembler::GenerateStringEqual(this as *mut StringBuiltinsAssembler, left, right, length);
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmStringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WasmStringAdd_NoMapCheckAssembler);
        WasmStringAdd_NoMapCheckAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmStringAdd_NoMapCheck".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1026,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmStringAdd_NoMapCheck);
        WasmStringAdd_NoMapCheckAssembler::GenerateWasmStringAdd_NoMapCheckImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAdd_NoMapCheckAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for WasmStringAdd_NoMapCheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringAdd_NoMapCheckAssembler) { WasmStringAdd_NoMapCheckAssembler::dtor(this) }
}

impl WasmStringAdd_NoMapCheckAssembler {
    pub unsafe fn GenerateWasmStringAdd_NoMapCheckImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            WasmStringAdd_NoMapCheckDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bac31.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            WasmStringAdd_NoMapCheckDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45161.p() }),
        );
        let context = Self::UncheckedParameter_Union_Smi_Context(this, WasmStringAdd_NoMapCheckDescriptor::kContext);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(StringBuiltinsAssembler::StringAdd(
                this as *mut StringBuiltinsAssembler,
                context,
                left,
                right,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: WasmStringAdd_NoMapCheckDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Union_Smi_Context(
        this: *mut Self,
        index: WasmStringAdd_NoMapCheckDescriptor_ParameterIndices,
    ) -> TNode_Union_Smi_Context {
        CodeAssembler::UncheckedParameter::<internal_Union_e13b5<Smi, Context>>(
            &raw mut (*this).base.base.base_CodeAssembler,
            index,
        )
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmStringCompare(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WasmStringCompareAssembler);
        WasmStringCompareAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmStringCompare".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1035,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmStringCompare);
        WasmStringCompareAssembler::GenerateWasmStringCompareImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCompareAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for WasmStringCompareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringCompareAssembler) { WasmStringCompareAssembler::dtor(this) }
}

impl WasmStringCompareAssembler {
    pub unsafe fn GenerateWasmStringCompareImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bc267.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            CompareNoContextDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62376.p() }),
        );
        StringBuiltinsAssembler::GenerateStringRelationalComparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            string_builtins_assembler_string_comparison::kCompare,
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: CompareNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    pub unsafe fn StringFromCodePointAt(state: *mut CodeAssemblerState) {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        rt::local!(assembler, StringFromCodePointAtAssembler);
        StringFromCodePointAtAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringFromCodePointAt".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1052,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringFromCodePointAt);
        StringFromCodePointAtAssembler::GenerateStringFromCodePointAtImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAtAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringFromCodePointAtAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringFromCodePointAtAssembler) { StringFromCodePointAtAssembler::dtor(this) }
}

impl StringFromCodePointAtAssembler {
    pub unsafe fn GenerateStringFromCodePointAtImpl(this: *mut Self) {
        let receiver = Self::Parameter_String_(
            this,
            StringAtAsStringDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e6626.p() }),
        );
        let position = Self::UncheckedParameter_IntPtrT(this, StringAtAsStringDescriptor::kPosition);
        // TODO(sigurds) Figure out if passing length as argument pays off.
        let length = CodeStubAssembler::LoadStringLengthAsWord(&raw mut (*this).base.base, receiver);
        // Load the character code at the {position} from the {receiver}.
        let code = StringBuiltinsAssembler::LoadSurrogatePairAt(
            this as *mut StringBuiltinsAssembler,
            receiver,
            length,
            position,
            unicode_encoding::UTF16,
        );
        // Create a String from the UTF16 encoded code point
        let result =
            StringBuiltinsAssembler::StringFromSingleUTF16EncodedCodePoint(this as *mut StringBuiltinsAssembler, code);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringAtAsStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: StringAtAsStringDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    // -----------------------------------------------------------------------------
    // ES6 section 21.1 String Objects

    /// https://tc39.es/ecma262/#sec-string.fromcharcode
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    pub unsafe fn StringFromCharCode(state: *mut CodeAssemblerState) {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        rt::local!(assembler, StringFromCharCodeAssembler);
        StringFromCharCodeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringFromCharCode".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1072,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringFromCharCode);
        StringFromCharCodeAssembler::GenerateStringFromCharCodeImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringFromCharCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringFromCharCodeAssembler) { StringFromCharCodeAssembler::dtor(this) }
}

impl StringFromCharCodeAssembler {
    pub unsafe fn GenerateStringFromCharCodeImpl(this: *mut Self) {
        // TODO(ishell): use constants from Descriptor once the JSFunction linkage
        // arguments are reordered.
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_StringFromCharCode_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let mut context = Self::Parameter_Context(
            this,
            Builtin_StringFromCharCode_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5936.p() }),
        );
        rt::local!(arguments, CodeStubArguments);
        CodeStubArguments::ctor(arguments, &raw mut (*this).base.base, argc);
        let unsigned_argc = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                &raw mut (*this).base.base,
                CodeStubArguments::GetLengthWithoutReceiver(arguments),
            )),
        );
        // Check if we have exactly one argument (plus the implicit receiver), i.e.
        // if the parent frame is not an inlined arguments frame.
        rt::local!(if_oneargument, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_oneargument,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_oneargument = rt::guard(if_oneargument);
        rt::local!(if_notoneargument, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notoneargument,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notoneargument = rt::guard(if_notoneargument);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeStubArguments::GetLengthWithoutReceiver(arguments)),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    1,
                )),
            )),
            if_oneargument,
            if_notoneargument,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_oneargument);
        // Single argument case, perform fast single character string cache lookup
        // for one-byte code units, or fall back to creating a single character
        // string on the fly otherwise.
        let code = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::AtIndex(arguments, 0));
        let code32 = CodeStubAssembler::TruncateTaggedToWord32(&raw mut (*this).base.base, context, code);
        const { assert!(String_::kMaxUtf16CodeUnit == kMaxUInt16) };
        let mut code16 = CodeStubAssembler::TruncateWord32ToUint16(&raw mut (*this).base.base, code32);
        let result = CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(&raw mut (*this).base.base, code16);
        CodeStubArguments::PopAndReturn(arguments, TNode::<JSAny>::new_T::<String_>(result));
        let mut code16 = TNode::<Word32T>::new();
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_notoneargument);
        {
            rt::local!(two_byte, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                two_byte,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _two_byte = rt::guard(two_byte);
            // Assume that the resulting string contains only one-byte characters.
            let mut one_byte_result = TNode::<String_>::new_T::<internal_Union_e13b5<SeqOneByteString, String_>>(
                TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    unsigned_argc,
                ),
            );
            rt::local!(var_max_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_max_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_max_index = rt::guard(var_max_index);
            // Iterate over the incoming arguments, converting them to 8-bit character
            // codes. Stop if any of the conversions generates a code that doesn't fit
            // in 8 bits.
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_max_index as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base.base_CodeAssembler),
            );
            {
                rt::temp!(t_1, __Cr_function_fn_12ddf);
                __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_ffc30(
                    t_1.p(),
                    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113 {
                        this_: this,
                        context: &raw mut context,
                        code16: &raw mut code16,
                        two_byte,
                        var_max_index,
                        one_byte_result: &raw mut one_byte_result,
                    },
                );
                CodeStubArguments::ForEach_ZoneVector_CodeAssemblerVariable_ptr_ref(
                    arguments,
                    &raw const vars,
                    t_1.live(),
                    TNode::<IntPtrT>::new(),
                    TNode::<IntPtrT>::new(),
                );
            }
            CodeStubArguments::PopAndReturn(arguments, TNode::<JSAny>::new_T::<String_>(one_byte_result));
            CodeStubAssembler::Bind(&raw mut (*this).base.base, two_byte);
            // At least one of the characters in the string requires a 16-bit
            // representation.  Allocate a SeqTwoByteString to hold the resulting
            // string.
            let mut two_byte_result = TNode::<String_>::new_T::<internal_Union_e13b5<SeqTwoByteString, String_>>(
                TorqueGeneratedExportedMacrosAssembler::AllocateSeqTwoByteString(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    unsigned_argc,
                ),
            );
            // Copy the characters that have already been put in the 8-bit string into
            // their corresponding positions in the new 16-bit string.
            let zero = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0);
            StringBuiltinsAssembler::CopyStringCharacters_String_(
                this as *mut StringBuiltinsAssembler,
                one_byte_result,
                two_byte_result,
                zero,
                zero,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                String_::ONE_BYTE_ENCODING,
                String_::TWO_BYTE_ENCODING,
            );
            // Write the character that caused the 8-bit to 16-bit fault.
            let max_index_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                UINT16_ELEMENTS,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag),
            );
            CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                machine_representation::kWord16,
                two_byte_result.to_Node_ptr(),
                max_index_offset.to_Node_ptr(),
                code16.to_Node_ptr(),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_max_index,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
                ),
            );
            // Resume copying the passed-in arguments from the same place where the
            // 8-bit copy stopped, but this time copying over all of the characters
            // using a 16-bit representation.
            {
                rt::temp!(t_2, __Cr_function_fn_12ddf);
                __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_ff350(
                    t_2.p(),
                    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159 {
                        this_: this,
                        context: &raw mut context,
                        var_max_index,
                        two_byte_result: &raw mut two_byte_result,
                    },
                );
                CodeStubArguments::ForEach_ZoneVector_CodeAssemblerVariable_ptr_ref(
                    arguments,
                    &raw const vars,
                    t_2.live(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                    TNode::<IntPtrT>::new(),
                );
            }
            CodeStubArguments::PopAndReturn(arguments, TNode::<JSAny>::new_T::<String_>(two_byte_result));
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113 {
    pub this_: *mut StringFromCharCodeAssembler,
    pub context: *mut TNode<Context>,
    pub code16: *mut TNode<Word32T>,
    pub two_byte: *mut CodeAssemblerLabel,
    pub var_max_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub one_byte_result: *mut TNode<String_>,
}

impl StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113 {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        let code32 =
            CodeStubAssembler::TruncateTaggedToWord32(&raw mut (*(*this).this_).base.base, *(*this).context, arg);
        const { assert!(String_::kMaxUtf16CodeUnit == kMaxUInt16) };
        *(*this).code16 = TNode::<Word32T>::new_T::<Uint16T>(CodeStubAssembler::TruncateWord32ToUint16(
            &raw mut (*(*this).this_).base.base,
            code32,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThan(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                *(*this).code16,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    String_::kMaxOneByteCharCode,
                )),
            )),
            (*this).two_byte,
            goto_hint::kNone,
        );
        // The {code16} fits into the SeqOneByteString {one_byte_result}.
        let offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            &raw mut (*(*this).this_).base.base,
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
            UINT8_ELEMENTS,
            SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            machine_representation::kWord8,
            (*(*this).one_byte_result).to_Node_ptr(),
            offset.to_Node_ptr(),
            (*(*this).code16).to_Node_ptr(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            (*this).var_max_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159 {
    pub this_: *mut StringFromCharCodeAssembler,
    pub context: *mut TNode<Context>,
    pub var_max_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub two_byte_result: *mut TNode<String_>,
}

impl StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159 {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        let code32 =
            CodeStubAssembler::TruncateTaggedToWord32(&raw mut (*(*this).this_).base.base, *(*this).context, arg);
        const { assert!(String_::kMaxUtf16CodeUnit == kMaxUInt16) };
        let code16 = CodeStubAssembler::TruncateWord32ToUint16(&raw mut (*(*this).this_).base.base, code32);
        let offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            &raw mut (*(*this).this_).base.base,
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
            UINT16_ELEMENTS,
            SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            machine_representation::kWord16,
            (*(*this).two_byte_result).to_Node_ptr(),
            offset.to_Node_ptr(),
            code16.to_Node_ptr(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            (*this).var_max_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
            ),
        );
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn MaybeCallFunctionAtSymbol(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<JSAny>,
        maybe_string: TNode<Object>,
        symbol: Handle<Symbol>,
        additional_property_to_check: PrototypeCheckAssembler_DescriptorIndexNameValue,
        regexp_call: *const __Cr_function_fn_d0930,
        generic_call: *const __Cr_function_fn_b4b16,
    ) {
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(object),
            )),
            out,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            out,
            goto_hint::kNone,
        );
        // Take the fast path for RegExps.
        // There's two conditions: {object} needs to be a fast regexp, and
        // {maybe_string} must be a string (we can't call ToString on the fast path
        // since it may mutate {object}).
        {
            rt::local!(stub_call, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                stub_call,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _stub_call = rt::guard(stub_call);
            rt::local!(slow_lookup, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                slow_lookup,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _slow_lookup = rt::guard(slow_lookup);
            let heap_object =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(maybe_string),
                )),
                slow_lookup,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            maybe_string,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                slow_lookup,
                goto_hint::kNone,
            );
            // Note we don't run a full (= permissive) check here, because passing the
            // check implies calling the fast variants of target builtins, which assume
            // we've already made their appropriate fast path checks. This is not the
            // case though; e.g.: some of the target builtins access flag getters.
            // TODO(jgruber): Handle slow flag accesses on the fast path and make this
            // permissive.
            rt::local!(regexp_asm, RegExpBuiltinsAssembler);
            RegExpBuiltinsAssembler::ctor(regexp_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
            let _regexp_asm = rt::guard(regexp_asm);
            RegExpBuiltinsAssembler::BranchIfFastRegExp(
                regexp_asm,
                context,
                heap_object,
                CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, heap_object),
                <Flags<u32>>::base_new_T_a7beb(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
                __Cr_optional_15d95::<PrototypeCheckAssembler_DescriptorIndexNameValue>::__Cr_new_T_389_124fd(
                    additional_property_to_check,
                ),
                stub_call,
                slow_lookup,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, stub_call);
            // TODO(jgruber): Add a no-JS scope once it exists.
            __Cr_function_fn_d0930::call(regexp_call);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow_lookup);
        }
        // Fall back to a slow lookup of {heap_object[symbol]}.
        //
        // The spec uses GetMethod({heap_object}, {symbol}), which has a few quirks:
        // * null values are turned into undefined, and
        // * an exception is thrown if the value is not undefined, null, or callable.
        // We handle the former by jumping to {out} for null values as well, while
        // the latter is already handled by the Call({maybe_func}) operation.
        let maybe_func = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            object,
            Handle::<Name>::new_T_172::<Symbol>(symbol),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                maybe_func,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f0f5.p() }),
            )),
            out,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                maybe_func,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27661.p() }),
            )),
            out,
            goto_hint::kNone,
        );
        // Attempt to call the function.
        __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(generic_call, maybe_func);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
    }

    pub unsafe fn IndexOfDollarChar(this: *mut Self, context: TNode<Context>, string: TNode<String_>) -> TNode<Smi> {
        let dollar_string =
            TNode::<String_>::new_T::<InternalizedString>(CodeAssembler::HeapConstantNoHole::<InternalizedString>(
                &raw mut (*this).base.base_CodeAssembler,
                FactoryBase::<Factory>::internal_dollar_string_af2da(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_CodeAssembler,
                )) as *mut FactoryBase<Factory>),
            ));
        let dollar_ix = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, String_, Smi, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::StringIndexOf,
                TNode::<Object>::new_T::<Context>(context),
                string,
                dollar_string,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            ),
            rt::EMPTY.as_ptr(),
        ));
        dollar_ix
    }

    /// https://tc39.es/ecma262/#sec-getsubstitution
    pub unsafe fn GetSubstitution(
        this: *mut Self,
        context: TNode<Context>,
        subject_string: TNode<String_>,
        match_start_index: TNode<Smi>,
        match_end_index: TNode<Smi>,
        replace_string: TNode<String_>,
    ) -> TNode<String_> {
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            replace_string,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _runtime = rt::guard(runtime);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        // In this primitive implementation we simply look for the next '$' char in
        // {replace_string}. If it doesn't exist, we can simply return
        // {replace_string} itself. If it does, then we delegate to
        // String::GetSubstitution, passing in the index of the first '$' to avoid
        // repeated scanning work.
        // TODO(jgruber): Possibly extend this in the future to handle more complex
        // cases without runtime calls.

        let dollar_index = Self::IndexOfDollarChar(this, context, replace_string);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(Self::SmiIsNegative(this, dollar_index)),
            out,
            runtime,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime);
        let matched = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, IntPtrT, IntPtrT, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StringSubstring,
            TNode::<Object>::new_T::<Context>(context),
            subject_string,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, match_start_index),
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, match_end_index),
        );
        let replacement_string =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_c7cd(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kGetSubstitution,
                    TNode::<Object>::new_T::<Context>(context),
                    matched,
                    subject_string,
                    match_start_index,
                    replace_string,
                    dollar_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<String_>::op_assign(var_result, replacement_string);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable::<String_>::value(var_result)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.replace
    pub unsafe fn StringPrototypeReplace(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        rt::local!(assembler, StringPrototypeReplaceAssembler);
        StringPrototypeReplaceAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeReplace".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1287,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringPrototypeReplace);
        StringPrototypeReplaceAssembler::GenerateStringPrototypeReplaceImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringPrototypeReplaceAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeReplaceAssembler) { StringPrototypeReplaceAssembler::dtor(this) }
}

impl StringPrototypeReplaceAssembler {
    pub unsafe fn GenerateStringPrototypeReplaceImpl(this: *mut Self) {
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        let receiver = Self::Parameter_JSAny(
            this,
            Builtin_StringPrototypeReplace_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e1a7d.p() }),
        );
        let search = Self::Parameter_JSAny(
            this,
            Builtin_StringPrototypeReplace_InterfaceDescriptor::kSearch,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7d8a.p() }),
        );
        let replace = Self::Parameter_JSAny(
            this,
            Builtin_StringPrototypeReplace_InterfaceDescriptor::kReplace,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a16f0.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_StringPrototypeReplace_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d0dba.p() }),
        );
        let smi_zero = CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            receiver,
            c"String.prototype.replace".as_ptr(),
        );
        // Redirect to replacer method if {search} is an Object and
        // {search[@@replace]} is not undefined.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(next);
            let if_regexp_call = StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304 {
                this_: this,
                context,
                search,
                receiver,
                replace,
            };
            let if_generic_call = StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308 {
                this_: this,
                context,
                search,
                receiver,
                replace,
            };
            {
                rt::temp!(t_1, __Cr_function_fn_d0930);
                rt::temp!(t_2, __Cr_function_fn_b4b16);
                StringBuiltinsAssembler::MaybeCallFunctionAtSymbol(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    search,
                    TNode::<Object>::new_T::<JSAny>(receiver),
                    FactoryBase::<Factory>::internal_replace_symbol_86ad2(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    ))
                        as *mut FactoryBase<Factory>),
                    PrototypeCheckAssembler_DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::kSymbolReplaceFunctionDescriptorIndex,
                        name_root_index: root_index::kreplace_symbol,
                        expected_value_context_index: Context::REGEXP_REPLACE_FUNCTION_INDEX as i32,
                    },
                    {
                        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_ff40f(t_1.p(), if_regexp_call);
                        t_1.live()
                    },
                    {
                        __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_18d79(t_2.p(), if_generic_call);
                        t_2.live()
                    },
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // Convert {receiver} and {search} to strings.

        let subject_string = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(receiver),
        );
        let search_string = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(search),
        );
        let subject_length = CodeStubAssembler::LoadStringLengthAsWord(&raw mut (*this).base.base, subject_string);
        let search_length = CodeStubAssembler::LoadStringLengthAsWord(&raw mut (*this).base.base, search_string);
        // Fast-path single-char {search}, long cons {receiver}, and simple string
        // {replace}.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(search_length),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        1,
                    )),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThan(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(subject_length),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<JSAny>(replace),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        replace,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                next,
                goto_hint::kNone,
            );
            let replace_string =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    replace,
                    rt::EMPTY.as_ptr(),
                ));
            let subject_instance_type = CodeStubAssembler::LoadInstanceType(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<String_>(subject_string),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsConsStringInstanceType(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::new_T::<Uint16T>(subject_instance_type),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsPositiveSmi(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<Smi>(StringBuiltinsAssembler::IndexOfDollarChar(
                        this as *mut StringBuiltinsAssembler,
                        context,
                        replace_string,
                    )),
                )),
                next,
                goto_hint::kNone,
            );
            // Searching by traversing a cons string tree and replace with cons of
            // slices works only when the replaced string is a single character, being
            // replaced by a simple string and only pays off for long strings.
            // TODO(jgruber): Reevaluate if this is still beneficial.
            // TODO(jgruber): TailCallRuntime when it correctly handles adapter frames.
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_1410::<String_, String_, String_>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kStringReplaceOneCharWithString,
                    TNode::<Object>::new_T::<Context>(context),
                    subject_string,
                    search_string,
                    replace_string,
                ),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // TODO(jgruber): Extend StringIndexOf to handle two-byte strings and
        // longer substrings - we can handle up to 8 chars (one-byte) / 4 chars
        // (2-byte).

        let match_start_index =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, String_, Smi, Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringIndexOf,
                    TNode::<Object>::new_T::<Context>(context),
                    subject_string,
                    search_string,
                    smi_zero,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Early exit if no match found.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_3 = rt::guard(next);
            rt::local!(return_subject, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                return_subject,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_subject = rt::guard(return_subject);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(StringBuiltinsAssembler::SmiIsNegative(
                    this as *mut StringBuiltinsAssembler,
                    match_start_index,
                )),
                next,
                goto_hint::kNone,
            );
            // The spec requires to perform ToString(replace) if the {replace} is not
            // callable even if we are going to exit here.
            // Since ToString() being applied to Smi does not have side effects for
            // numbers we can skip it.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<JSAny>(replace),
                )),
                return_subject,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallableMap(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::LoadMap(
                        &raw mut (*this).base.base,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            replace,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                )),
                return_subject,
                goto_hint::kNone,
            );
            // TODO(jgruber): Could introduce ToStringSideeffectsStub which only
            // performs observable parts of ToString.
            CodeStubAssembler::ToString_Inline(
                &raw mut (*this).base.base,
                context,
                TNode::<Object>::new_T::<JSAny>(replace),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, return_subject);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, return_subject);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Object>::new_T::<String_>(subject_string),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        let match_end_index = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base,
            match_start_index,
            CodeStubAssembler::SmiFromIntPtr(&raw mut (*this).base.base, search_length),
        );
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(CodeStubAssembler::EmptyStringConstant(
                &raw mut (*this).base.base,
            )),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        // Compute the prefix.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_4 = rt::guard(next);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    match_start_index,
                    smi_zero,
                )),
                next,
                goto_hint::kNone,
            );
            let prefix =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, IntPtrT, IntPtrT, Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        builtin::StringSubstring,
                        TNode::<Object>::new_T::<Context>(context),
                        subject_string,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                        CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, match_start_index),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<String_>::op_assign(var_result, prefix);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // Compute the string to replace with.

        rt::local!(if_iscallablereplace, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_iscallablereplace,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_iscallablereplace = rt::guard(if_iscallablereplace);
        rt::local!(if_notcallablereplace, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notcallablereplace,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notcallablereplace = rt::guard(if_notcallablereplace);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(replace),
            )),
            if_notcallablereplace,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallableMap(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadMap(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        replace,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            )),
            if_iscallablereplace,
            if_notcallablereplace,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_iscallablereplace);
        let replacement =
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call_TNode_Context_TNode_JSAny_TNode_JSAny_T_T_T_51::<
                String_,
                Smi,
                String_,
            >(
                &raw mut (*this).base.base,
                context,
                replace,
                TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    &raw mut (*this).base.base,
                )),
                search_string,
                match_start_index,
                subject_string,
            ));
        let replacement_string = CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, replacement);
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<String_, String_, Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringAdd_NoMapCheck,
                    TNode::<Object>::new_T::<Context>(context),
                    TypedCodeAssemblerVariable::<String_>::value(var_result),
                    replacement_string,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_notcallablereplace);
        let replace_string = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(replace),
        );
        let replacement = TNode::<Object>::new_T::<String_>(StringBuiltinsAssembler::GetSubstitution(
            this as *mut StringBuiltinsAssembler,
            context,
            subject_string,
            match_start_index,
            match_end_index,
            replace_string,
        ));
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<String_, Object, Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringAdd_NoMapCheck,
                    TNode::<Object>::new_T::<Context>(context),
                    TypedCodeAssemblerVariable::<String_>::value(var_result),
                    replacement,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, out);
        let suffix = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, IntPtrT, IntPtrT, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::StringSubstring,
            TNode::<Object>::new_T::<Context>(context),
            subject_string,
            CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, match_end_index),
            subject_length,
        );
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<String_, Object, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::StringAdd_NoMapCheck,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<String_>::value(var_result),
            suffix,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.replace
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304 {
    pub this_: *mut StringPrototypeReplaceAssembler,
    pub context: TNode<Context>,
    pub search: TNode<JSAny>,
    pub receiver: TNode<JSAny>,
    pub replace: TNode<JSAny>,
}

impl StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSAny, JSAny, JSAny, Object>(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                builtin::RegExpReplace,
                TNode::<Object>::new_T::<Context>((*this).context),
                (*this).search,
                (*this).receiver,
                (*this).replace,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308 {
    pub this_: *mut StringPrototypeReplaceAssembler,
    pub context: TNode<Context>,
    pub search: TNode<JSAny>,
    pub receiver: TNode<JSAny>,
    pub replace: TNode<JSAny>,
}

impl StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_T_51::<
                JSAny,
            >(
                &raw mut (*(*this).this_).base.base,
                (*this).context,
                fn_,
                (*this).search,
                (*this).receiver,
                (*this).replace,
            )),
        );
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.matchAll
    pub unsafe fn StringPrototypeMatchAll(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        rt::local!(assembler, StringPrototypeMatchAllAssembler);
        StringPrototypeMatchAllAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeMatchAll".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1452,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringPrototypeMatchAll);
        StringPrototypeMatchAllAssembler::GenerateStringPrototypeMatchAllImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringPrototypeMatchAllAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeMatchAllAssembler) { StringPrototypeMatchAllAssembler::dtor(this) }
}

impl StringPrototypeMatchAllAssembler {
    pub unsafe fn GenerateStringPrototypeMatchAllImpl(this: *mut Self) {
        let method_name: *const i8 = c"String.prototype.matchAll".as_ptr();
        let mut context = Self::Parameter_Context(
            this,
            Builtin_StringPrototypeMatchAll_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9c3af.p() }),
        );
        let mut maybe_regexp = Self::Parameter_JSAny(
            this,
            Builtin_StringPrototypeMatchAll_InterfaceDescriptor::kRegexp,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1d76b.p() }),
        );
        let mut receiver = Self::Parameter_JSAny(
            this,
            Builtin_StringPrototypeMatchAll_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04ac9.p() }),
        );
        let mut native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        // 1. Let O be ? RequireObjectCoercible(this value).
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            receiver,
            method_name,
        );
        rt::local!(regexp_asm, RegExpMatchAllAssembler);
        RegExpMatchAllAssembler::ctor(regexp_asm, CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler));
        let _regexp_asm = rt::guard(regexp_asm);
        {
            rt::local!(fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                fast,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _fast = rt::guard(fast);
            rt::local!(slow, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                slow,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _slow = rt::guard(slow);
            rt::local!(throw_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                throw_exception,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_exception = rt::guard(throw_exception);
            rt::local!(throw_flags_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                throw_flags_exception,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_flags_exception = rt::guard(throw_flags_exception);
            rt::local!(maybe_call_matcher, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                maybe_call_matcher,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _maybe_call_matcher = rt::guard(maybe_call_matcher);
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(next);
            // 2. If regexp is an Object, then
            //   a. Let isRegExp be ? IsRegExp(regexp).
            //   b. If isRegExp is true, then
            //     i. Let flags be ? Get(regexp, "flags").
            //    ii. Perform ? RequireObjectCoercible(flags).
            //   iii. If ? ToString(flags) does not contain "g", throw a
            //        TypeError exception.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<JSAny>(maybe_regexp),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        maybe_regexp,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                next,
                goto_hint::kNone,
            );
            let heap_maybe_regexp =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    maybe_regexp,
                    rt::EMPTY.as_ptr(),
                ));
            RegExpBuiltinsAssembler::BranchIfFastRegExpForMatch(
                regexp_asm as *mut RegExpBuiltinsAssembler,
                context,
                TNode::<HeapObject>::new_T::<JSAnyNotSmi>(heap_maybe_regexp),
                fast,
                slow,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, fast);
            let is_global = RegExpBuiltinsAssembler::FastFlagGetter(
                regexp_asm as *mut RegExpBuiltinsAssembler,
                <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<
                    JSAnyNotSmi,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    heap_maybe_regexp,
                    rt::EMPTY.as_ptr(),
                )),
                JSRegExp::kGlobal,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_global),
                maybe_call_matcher,
                throw_exception,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, slow);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsRegExp(
                    &raw mut (*regexp_asm).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    TNode::<JSAny>::new_T::<JSAnyNotSmi>(heap_maybe_regexp),
                )),
                maybe_call_matcher,
                goto_hint::kNone,
            );
            let flags = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base,
                context,
                TNode::<JSAny>::new_T::<JSAnyNotSmi>(heap_maybe_regexp),
                Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_flags_string_815e3(
                    Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler))
                        as *mut FactoryBase<Factory>,
                )),
            ));
            // TODO(syg): Implement a RequireObjectCoercible with more flexible error
            // messages.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNullOrUndefined(
                    &raw mut (*this).base.base,
                    flags,
                )),
                throw_flags_exception,
                goto_hint::kNone,
            );
            let flags_string = CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, flags);
            let global_char_string =
                CodeAssembler::StringConstant(&raw mut (*this).base.base.base_CodeAssembler, c"g".as_ptr());
            let global_ix =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, String_, Smi, Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        builtin::StringIndexOf,
                        TNode::<Object>::new_T::<Context>(context),
                        flags_string,
                        global_char_string,
                        CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    global_ix,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, -1),
                )),
                throw_exception,
                maybe_call_matcher,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, throw_exception);
            CodeStubAssembler::ThrowTypeError(
                &raw mut (*this).base.base,
                context,
                message_template::kRegExpGlobalInvokedOnNonGlobal,
                method_name,
                std::ptr::null::<i8>(),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, throw_flags_exception);
            CodeStubAssembler::ThrowTypeError(
                &raw mut (*this).base.base,
                context,
                message_template::kStringMatchAllNullOrUndefinedFlags,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            //   a. Let matcher be ? GetMethod(regexp, %Symbol.matchAll%).
            //   b. If matcher is not undefined, then
            //     i. Return ? Call(matcher, regexp, « O »).
            CodeStubAssembler::Bind(&raw mut (*this).base.base, maybe_call_matcher);
            let if_regexp_call = StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523 {
                this_: this,
                receiver: &raw mut receiver,
                context: &raw mut context,
                native_context: &raw mut native_context,
                maybe_regexp: &raw mut maybe_regexp,
            };
            let if_generic_call = StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531 {
                this_: this,
                context,
                maybe_regexp,
                receiver,
            };
            {
                rt::temp!(t_1, __Cr_function_fn_d0930);
                rt::temp!(t_2, __Cr_function_fn_b4b16);
                StringBuiltinsAssembler::MaybeCallFunctionAtSymbol(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    maybe_regexp,
                    TNode::<Object>::new_T::<JSAny>(receiver),
                    FactoryBase::<Factory>::internal_match_all_symbol_56dbd(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    ))
                        as *mut FactoryBase<Factory>),
                    PrototypeCheckAssembler_DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::kSymbolMatchAllFunctionDescriptorIndex,
                        name_root_index: root_index::kmatch_all_symbol,
                        expected_value_context_index: Context::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32,
                    },
                    {
                        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_e030c(t_1.p(), if_regexp_call);
                        t_1.live()
                    },
                    {
                        __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_07036(t_2.p(), if_generic_call);
                        t_2.live()
                    },
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // 3. Let S be ? ToString(O).
        let s = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(receiver),
        );
        // 4. Let rx be ? RegExpCreate(R, "g").
        let rx = TorqueGeneratedExportedMacrosAssembler::RegExpCreate_TNode_NativeContext(
            &raw mut (*regexp_asm).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            native_context,
            maybe_regexp,
            CodeAssembler::StringConstant(&raw mut (*this).base.base.base_CodeAssembler, c"g".as_ptr()),
        );
        // 5. Return ? Invoke(rx, %Symbol.matchAll%, « S »).
        let match_all_func = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            rx,
            Handle::<Name>::new_T_172::<Symbol>(FactoryBase::<Factory>::internal_match_all_symbol_56dbd(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler))
                    as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_51::<
                String_,
            >(&raw mut (*this).base.base, context, match_all_func, rx, s)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523 {
    pub this_: *mut StringPrototypeMatchAllAssembler,
    pub receiver: *mut TNode<JSAny>,
    pub context: *mut TNode<Context>,
    pub native_context: *mut TNode<NativeContext>,
    pub maybe_regexp: *mut TNode<JSAny>,
}

impl StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // MaybeCallFunctionAtSymbol guarantees fast path is chosen only if
        // maybe_regexp is a fast regexp and receiver is a string.
        let s = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<JSAny>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            *(*this).receiver,
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(TorqueGeneratedExportedMacrosAssembler::RegExpPrototypeMatchAllImpl(
                &raw mut (*(*this).this_).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                *(*this).context,
                *(*this).native_context,
                *(*this).maybe_regexp,
                TNode::<JSAny>::new_T::<String_>(s),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531 {
    pub this_: *mut StringPrototypeMatchAllAssembler,
    pub context: TNode<Context>,
    pub maybe_regexp: TNode<JSAny>,
    pub receiver: TNode<JSAny>,
}

impl StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(
                CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_51::<JSAny>(
                    &raw mut (*(*this).this_).base.base,
                    (*this).context,
                    fn_,
                    (*this).maybe_regexp,
                    (*this).receiver,
                ),
            ),
        );
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn StringToArray(
        this: *mut Self,
        context: TNode<NativeContext>,
        subject_string: TNode<String_>,
        subject_length: TNode<Smi>,
        limit_number: TNode_Number,
    ) -> TNode<JSArray> {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(call_runtime);
        rt::local!(fill_thehole_and_call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            fill_thehole_and_call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _fill_thehole_and_call_runtime = rt::guard(fill_thehole_and_call_runtime);
        rt::local!(result_array, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            result_array,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _result_array = rt::guard(result_array);
        let instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(subject_string),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsOneByteStringInstanceType(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        // Try to use cached one byte characters.
        {
            let length_smi: TNode<Smi> = {
                rt::temp!(t_1, __Cr_function_7c2b3<TNode<Smi>>);
                rt::temp!(t_2, __Cr_function_7c2b3<TNode<Smi>>);
                CodeStubAssembler::Select::<Smi, { PhiMachineRepresentationOf_Smi }>(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode::<MaybeObject>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(limit_number),
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_3c51e(
                            t_1.p(),
                            StringBuiltinsAssembler_StringToArray_Lambda_1577 {
                                this_: this,
                                limit_number,
                                subject_length,
                            },
                        );
                        t_1.live()
                    },
                    {
                        __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_cad42(
                            t_2.p(),
                            StringBuiltinsAssembler_StringToArray_Lambda_1578 { subject_length },
                        );
                        t_2.live()
                    },
                    branch_hint::kNone,
                )
            };
            let length = CodeStubAssembler::SmiToIntPtr(this as *mut CodeStubAssembler, length_smi);
            rt::local!(to_direct, ToDirectStringAssembler);
            ToDirectStringAssembler::ctor(
                to_direct,
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
                subject_string,
                <Flags<u32>>::base_new_fa6b1(),
            );
            let _to_direct = rt::guard(to_direct);
            ToDirectStringAssembler::TryToDirect(to_direct, call_runtime);
            // The extracted direct string may be two-byte even though the wrapping
            // string is one-byte.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(ToDirectStringAssembler::IsOneByte(to_direct)),
                call_runtime,
                goto_hint::kNone,
            );
            let mut elements =
                <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                    FixedArrayBase,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::AllocateFixedArray_IntPtrT(
                        this as *mut CodeStubAssembler,
                        PACKED_ELEMENTS,
                        length,
                        <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                        __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // The allocation above may have internalized a shared subject, forwarding
            // it to a ThinString or freeing an external resource, which would leave
            // the pointer below pointing at unrelated heap data.
            ToDirectStringAssembler::BailIfTransitioned(to_direct, fill_thehole_and_call_runtime);
            // Don't allocate anything while {string_data} is live!
            let mut string_data = ToDirectStringAssembler::PointerToData(to_direct, fill_thehole_and_call_runtime);
            let mut string_data_offset = ToDirectStringAssembler::offset(to_direct);
            {
                rt::temp!(t_3, __Cr_function_fn_dc6de);
                CodeStubAssembler::BuildFastLoop_IntPtrT(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    length,
                    {
                        __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_c6d9b(
                            t_3.p(),
                            StringBuiltinsAssembler_StringToArray_Lambda_1602 {
                                this_: this,
                                string_data: &raw mut string_data,
                                string_data_offset: &raw mut string_data_offset,
                                elements: &raw mut elements,
                            },
                        );
                        t_3.live()
                    },
                    1,
                    CodeStubAssembler::kNoLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
            let array_map =
                CodeStubAssembler::LoadJSArrayElementsMap(this as *mut CodeStubAssembler, PACKED_ELEMENTS, context);
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                result_array,
                CodeStubAssembler::AllocateJSArray_TNode_Map(
                    this as *mut CodeStubAssembler,
                    array_map,
                    TNode::<FixedArrayBase>::new_T::<FixedArray>(elements),
                    length_smi,
                    __Cr_optional_15d95::<TNode<AllocationSite>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    JSArray::kHeaderSize,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fill_thehole_and_call_runtime);
            CodeStubAssembler::FillFixedArrayWithValue_IntPtrT(
                this as *mut CodeStubAssembler,
                PACKED_ELEMENTS,
                elements,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                length,
                root_index::kTheHoleValue,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_runtime);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_runtime);
        TypedCodeAssemblerVariable::<JSArray>::op_assign(
            result_array,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<
                    String_,
                    internal_Union_e13b5<Smi, HeapNumber>,
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringToArray,
                    TNode::<Object>::new_T::<NativeContext>(context),
                    subject_string,
                    limit_number,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::<JSArray>::value(result_array)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringToArray_Lambda_1577 {
    pub this_: *mut StringBuiltinsAssembler,
    pub limit_number: TNode_Number,
    pub subject_length: TNode<Smi>,
}

impl StringBuiltinsAssembler_StringToArray_Lambda_1577 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeStubAssembler::SmiMin(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                internal_Union_e13b5<Smi, HeapNumber>,
            >(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                (*this).limit_number,
                rt::EMPTY.as_ptr(),
            )),
            (*this).subject_length,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringToArray_Lambda_1578 {
    pub subject_length: TNode<Smi>,
}

impl StringBuiltinsAssembler_StringToArray_Lambda_1578 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> { (*this).subject_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringToArray_Lambda_1602 {
    pub this_: *mut StringBuiltinsAssembler,
    pub string_data: *mut TNode<RawPtrT>,
    pub string_data_offset: *mut TNode<IntPtrT>,
    pub elements: *mut TNode<FixedArray>,
}

impl StringBuiltinsAssembler_StringToArray_Lambda_1602 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        // TODO(jkummerow): Implement a CSA version of
        // DisallowGarbageCollection and use that to guard
        // ToDirectStringAssembler.PointerToData().
        let char_code = CodeAssembler::Load_Uint8T_TNode_WordT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*(*this).string_data).to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                index,
                *(*this).string_data_offset,
            )),
        );
        let entry = CodeStubAssembler::StringFromSingleCharCode((*this).this_ as *mut CodeStubAssembler, char_code);
        // TODO(ishell): make it possible to skip write barriers here.
        // The single-character strings are in RO space so it should
        // be safe to skip the write barriers.
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).elements,
            index,
            TNode::<Object>::new_T::<String_>(entry),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.split
    pub unsafe fn StringPrototypeSplit(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        rt::local!(assembler, StringPrototypeSplitAssembler);
        StringPrototypeSplitAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeSplit".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1643,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringPrototypeSplit);
        StringPrototypeSplitAssembler::GenerateStringPrototypeSplitImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringPrototypeSplitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeSplitAssembler) { StringPrototypeSplitAssembler::dtor(this) }
}

impl StringPrototypeSplitAssembler {
    pub unsafe fn GenerateStringPrototypeSplitImpl(this: *mut Self) {
        let kSeparatorArg: i32 = 0;
        let kLimitArg: i32 = 1;
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_StringPrototypeSplit_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base, argc);
        let mut receiver = CodeStubArguments::GetReceiver(args);
        let separator = CodeStubArguments::GetOptionalArgumentValue(args, kSeparatorArg);
        let limit = CodeStubArguments::GetOptionalArgumentValue(args, kLimitArg);
        let mut context = Self::Parameter_NativeContext(
            this,
            Builtin_StringPrototypeSplit_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00144.p() }),
        );
        let smi_zero = CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(context),
            receiver,
            c"String.prototype.split".as_ptr(),
        );
        // Redirect to splitter method if {separator} is an Object and
        // {separator[@@split]} is not undefined.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(next);
            let if_regexp_call = StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665 {
                args,
                this_: this,
                context: &raw mut context,
                separator: &raw const separator,
                receiver: &raw mut receiver,
                limit: &raw const limit,
            };
            let if_generic_call = StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669 {
                args,
                this_: this,
                context: &raw mut context,
                separator: &raw const separator,
                receiver: &raw mut receiver,
                limit: &raw const limit,
            };
            {
                rt::temp!(t_1, __Cr_function_fn_d0930);
                rt::temp!(t_2, __Cr_function_fn_b4b16);
                StringBuiltinsAssembler::MaybeCallFunctionAtSymbol(
                    this as *mut StringBuiltinsAssembler,
                    TNode::<Context>::new_T::<NativeContext>(context),
                    separator,
                    TNode::<Object>::new_T::<JSAny>(receiver),
                    FactoryBase::<Factory>::internal_split_symbol_ba870(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    ))
                        as *mut FactoryBase<Factory>),
                    PrototypeCheckAssembler_DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::kSymbolSplitFunctionDescriptorIndex,
                        name_root_index: root_index::ksplit_symbol,
                        expected_value_context_index: Context::REGEXP_SPLIT_FUNCTION_INDEX as i32,
                    },
                    {
                        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8682f(t_1.p(), if_regexp_call);
                        t_1.live()
                    },
                    {
                        __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_33921(t_2.p(), if_generic_call);
                        t_2.live()
                    },
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // String and integer conversions.

        let subject_string = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            TNode::<Context>::new_T::<NativeContext>(context),
            TNode::<Object>::new_T::<JSAny>(receiver),
        );
        let limit_number: TNode_Number = {
            rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_4, __Cr_function_7c2b3<TNode_Number>);
            CodeStubAssembler::Select::<internal_Union_e13b5<Smi, HeapNumber>, { PhiMachineRepresentationOf_Number }>(
                &raw mut (*this).base.base,
                CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<JSAny>(limit),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5f9db.p() }),
                ),
                {
                    __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_ea226(
                        t_3.p(),
                        StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687 { this_: this },
                    );
                    t_3.live()
                },
                {
                    __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_d8893(
                        t_4.p(),
                        StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688 {
                            this_: this,
                            context,
                            limit,
                        },
                    );
                    t_4.live()
                },
                branch_hint::kNone,
            )
        };
        let separator_string = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            TNode::<Context>::new_T::<NativeContext>(context),
            TNode::<Object>::new_T::<JSAny>(separator),
        );
        rt::local!(return_empty_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_empty_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_empty_array = rt::guard(return_empty_array);
        rt::local!(return_subject_as_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_subject_as_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_subject_as_array = rt::guard(return_subject_as_array);
        // Shortcut for {limit} == 0.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(limit_number),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(smi_zero),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_69fd5.p() }),
            )),
            return_empty_array,
            goto_hint::kNone,
        );
        // ECMA-262 says that if {separator} is undefined, the result should
        // be an array of size 1 containing the entire string.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<JSAny>(separator),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95ded.p() }),
            )),
            return_subject_as_array,
            goto_hint::kNone,
        );
        // If the separator string is empty then return the elements in the subject.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::LoadStringLengthAsSmi(&raw mut (*this).base.base, separator_string),
                    smi_zero,
                )),
                next,
                goto_hint::kNone,
            );
            let subject_length = CodeStubAssembler::LoadStringLengthAsSmi(&raw mut (*this).base.base, subject_string);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    subject_length,
                    smi_zero,
                )),
                return_empty_array,
                goto_hint::kNone,
            );
            CodeStubArguments::PopAndReturn(
                args,
                TNode::<JSAny>::new_T::<JSArray>(StringBuiltinsAssembler::StringToArray(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    subject_string,
                    subject_length,
                    limit_number,
                )),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // Fast path for a separator that does not occur in the subject string.
        let first_index =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, String_, Smi, Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringIndexOf,
                    TNode::<Object>::new_T::<NativeContext>(context),
                    subject_string,
                    separator_string,
                    smi_zero,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(next_split, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            next_split,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _next_split = rt::guard(next_split);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                &raw mut (*this).base.base,
                first_index,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, -1),
            )),
            return_subject_as_array,
            next_split,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, next_split);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
            String_,
            String_,
            internal_Union_e13b5<Smi, HeapNumber>,
            Smi,
            JSAny,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kStringSplit,
            TNode::<Object>::new_T::<NativeContext>(context),
            subject_string,
            separator_string,
            limit_number,
            first_index,
        );
        CodeStubArguments::PopAndReturn(args, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_empty_array);
        let kind = PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::LoadNativeContext(
            &raw mut (*this).base.base,
            TNode::<Context>::new_T::<NativeContext>(context),
        );
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, kind, native_context);
        let length = smi_zero;
        let capacity = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        let result = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
            &raw mut (*this).base.base,
            kind,
            array_map,
            capacity,
            length,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSArray>(result));
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_subject_as_array);
        let kind = PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::LoadNativeContext(
            &raw mut (*this).base.base,
            TNode::<Context>::new_T::<NativeContext>(context),
        );
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, kind, native_context);
        let length = CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1);
        let capacity = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1);
        let result = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
            &raw mut (*this).base.base,
            kind,
            array_map,
            capacity,
            length,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        let fixed_array =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadElements(
                    &raw mut (*this).base.base,
                    TNode::<JSObject>::new_T::<JSArray>(result),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            fixed_array,
            0,
            TNode::<Object>::new_T::<String_>(subject_string),
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSArray>(result));
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(
        this: *mut Self,
        index: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<NativeContext> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::Parameter_NativeContext(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.split
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665 {
    pub args: *mut CodeStubArguments,
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: *mut TNode<NativeContext>,
    pub separator: *const TNode<JSAny>,
    pub receiver: *mut TNode<JSAny>,
    pub limit: *const TNode<JSAny>,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeStubArguments::PopAndReturn(
            (*this).args,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSAny, JSAny, JSAny, JSAny>(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                builtin::RegExpSplit,
                TNode::<Object>::new_T::<NativeContext>(*(*this).context),
                *(*this).separator,
                *(*this).receiver,
                *(*this).limit,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669 {
    pub args: *mut CodeStubArguments,
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: *mut TNode<NativeContext>,
    pub separator: *const TNode<JSAny>,
    pub receiver: *mut TNode<JSAny>,
    pub limit: *const TNode<JSAny>,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        CodeStubArguments::PopAndReturn(
            (*this).args,
            CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_T_51::<JSAny>(
                &raw mut (*(*this).this_).base.base,
                TNode::<Context>::new_T::<NativeContext>(*(*this).context),
                fn_,
                *(*this).separator,
                *(*this).receiver,
                *(*this).limit,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687 {
    pub this_: *mut StringPrototypeSplitAssembler,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        CodeAssembler::NumberConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, kMaxUInt32 as f64)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688 {
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: TNode<NativeContext>,
    pub limit: TNode<JSAny>,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        CodeStubAssembler::ToUint32(
            &raw mut (*(*this).this_).base.base,
            TNode::<Context>::new_T::<NativeContext>((*this).context),
            TNode::<Object>::new_T::<JSAny>((*this).limit),
        )
    }
}

impl Generate {
    pub unsafe fn StringSubstring(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringSubstringAssembler);
        StringSubstringAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringSubstring".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1762,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringSubstring);
        StringSubstringAssembler::GenerateStringSubstringImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSubstringAssembler {
    pub base: StringBuiltinsAssembler,
}

impl rt::Destroy for StringSubstringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringSubstringAssembler) { StringSubstringAssembler::dtor(this) }
}

impl StringSubstringAssembler {
    pub unsafe fn GenerateStringSubstringImpl(this: *mut Self) {
        let string = Self::Parameter_String_(
            this,
            StringSubstringDescriptor::kString,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bec61.p() }),
        );
        let from = Self::UncheckedParameter_IntPtrT(this, StringSubstringDescriptor::kFrom);
        let to = Self::UncheckedParameter_IntPtrT(this, StringSubstringDescriptor::kTo);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(StringBuiltinsAssembler::SubString(
                this as *mut StringBuiltinsAssembler,
                string,
                from,
                to,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringSubstringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: StringSubstringDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl StringBuiltinsAssembler {
    /// Return the |word32| codepoint at {index}. Supports SeqStrings and
    /// ExternalStrings.
    /// TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn LoadSurrogatePairAt(
        this: *mut Self,
        string: TNode<String_>,
        length: TNode<IntPtrT>,
        index: TNode<IntPtrT>,
        encoding: UnicodeEncoding,
    ) -> TNode<Int32T> {
        rt::local!(handle_surrogate_pair, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            handle_surrogate_pair,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _handle_surrogate_pair = rt::guard(handle_surrogate_pair);
        rt::local!(return_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(return_result);
        rt::local!(var_result, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(var_trail, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_trail,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_trail = rt::guard(var_trail);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_result,
            TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::StringCharCodeAt(
                this as *mut CodeStubAssembler,
                string,
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(index),
                ),
            )),
        );
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_trail,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_result),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xD800,
                )),
            )),
            return_result,
            goto_hint::kNone,
        );
        let next_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(next_index),
                TNode::<WordT>::new_T::<IntPtrT>(length),
            )),
            return_result,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_trail,
            TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::StringCharCodeAt(
                this as *mut CodeStubAssembler,
                string,
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(next_index),
                ),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_trail),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xDC00,
                )),
            )),
            handle_surrogate_pair,
            return_result,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, handle_surrogate_pair);
        let lead = TypedCodeAssemblerVariable::<Int32T>::value(var_result);
        let trail = TypedCodeAssemblerVariable::<Int32T>::value(var_trail);
        // Check that this path is only taken if a surrogate pair is found
        match encoding {
            unicode_encoding::UTF16 => {
                // Need to swap the order for big-endian platforms
                TypedCodeAssemblerVariable::<Int32T>::op_assign(
                    var_result,
                    CodeAssembler::Word32Or_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32Shl_TNode_Int32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            trail,
                            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 16),
                        ),
                        lead,
                    ),
                );
            }
            unicode_encoding::UTF32 => {
                // Convert UTF16 surrogate pair into |word32| code point, encoded as
                // UTF32.
                let surrogate_offset = CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0x10000 - (0xD800 << 10) - 0xDC00,
                );
                // (lead << 10) + trail + SURROGATE_OFFSET
                TypedCodeAssemblerVariable::<Int32T>::op_assign(
                    var_result,
                    CodeAssembler::Int32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32Shl_TNode_Int32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            lead,
                            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 10),
                        ),
                        CodeAssembler::Int32Add(&raw mut (*this).base.base_CodeAssembler, trail, surrogate_offset),
                    ),
                );
            }
            _ => {}
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_result);
        TypedCodeAssemblerVariable::<Int32T>::value(var_result)
    }

    pub unsafe fn HasUnpairedSurrogate(
        this: *mut Self,
        string: TNode<String_>,
        if_indirect: *mut CodeAssemblerLabel,
    ) -> TNode<BoolT> {
        let instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(string),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (kIsIndirectStringMask | kUncachedExternalStringMask) as i32,
                    ),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_indirect,
            goto_hint::kNone,
        );
        let string_data = Self::DirectStringData(this, string, TNode::<Word32T>::new_T::<Uint16T>(instance_type));
        let length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string);
        let has_unpaired_surrogate = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::has_unpaired_surrogate(),
        );
        CodeAssembler::UncheckedCast_Node_ptr::<BoolT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<RawPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                has_unpaired_surrogate.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Uint32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), string_data),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), length),
            ),
        )
    }

    pub unsafe fn ReplaceUnpairedSurrogates(
        this: *mut Self,
        source: TNode<String_>,
        dest: TNode<String_>,
        if_indirect: *mut CodeAssemblerLabel,
    ) {
        let source_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<String_>(source),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(source_instance_type),
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (kIsIndirectStringMask | kUncachedExternalStringMask) as i32,
                    ),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_indirect,
            goto_hint::kNone,
        );
        let source_data =
            Self::DirectStringData(this, source, TNode::<Word32T>::new_T::<Uint16T>(source_instance_type));
        // The destination string is a freshly allocated TwoByteSeqString, and so is
        // always direct.
        let dest_data = Self::DirectStringData(
            this,
            dest,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
            )),
        );
        let length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, source);
        let replace_unpaired_surrogates = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::replace_unpaired_surrogates(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, RawPtrT, IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            replace_unpaired_surrogates.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), source_data),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_data),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), length),
        );
    }

    pub unsafe fn BranchIfStringPrimitiveWithNoCustomIteration(
        this: *mut Self,
        object: TNode<JSAnyNotSmi>,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSAnyNotSmi>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check that the String iterator hasn't been modified in a way that would
        // affect iteration.
        let protector_cell = CodeStubAssembler::StringIteratorProtectorConstant(this as *mut CodeStubAssembler);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<PropertyCell>(protector_cell),
                    offset_of!(PropertyCell, value_) as i32,
                )),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Protectors::kProtectorValid,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d35d.p() }),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
    }

    /// Copies |character_count| elements from |from_string| to |to_string|
    /// starting at the |from_index|'th character. |from_string| and |to_string|
    /// can either be one-byte strings or two-byte strings, although if
    /// |from_string| is two-byte, then |to_string| must be two-byte.
    /// |from_index|, |to_index| and |character_count| must be intptr_ts s.t. 0 <=
    /// |from_index| <= |from_index| + |character_count| <= from_string.length and
    /// 0 <= |to_index| <= |to_index| + |character_count| <= to_string.length.
    /// LINT.IfChange
    pub unsafe fn CopyStringCharacters_RawPtrT(
        this: *mut Self,
        mut from_string: TNode<RawPtrT>,
        mut to_string: TNode<String_>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        from_encoding: String__Encoding,
        to_encoding: String__Encoding,
    ) {
        // from_string could be either a String or a RawPtrT in the case we pass in
        // faked sequential strings when handling external subject strings.
        let from_one_byte = from_encoding == String_::ONE_BYTE_ENCODING;
        let to_one_byte = to_encoding == String_::ONE_BYTE_ENCODING;
        CodeAssembler::Comment_i8_array_ref_c23a(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"CopyStringCharacters ".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8aa71.p() }),
            ),
            if from_one_byte {
                c"ONE_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            } else {
                c"TWO_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            },
            c" -> ".as_ptr() as *const [i8; 5],
            if to_one_byte {
                c"ONE_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            } else {
                c"TWO_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            },
        );
        let from_kind: ElementsKind = if from_one_byte { UINT8_ELEMENTS } else { UINT16_ELEMENTS };
        let to_kind: ElementsKind = if to_one_byte { UINT8_ELEMENTS } else { UINT16_ELEMENTS };
        let header_size = SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag);
        let from_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            from_index,
            from_kind,
            header_size,
        );
        let to_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            to_index,
            to_kind,
            header_size,
        );
        let byte_count = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            character_count,
            from_kind,
            0,
        );
        let limit_offset =
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, from_offset, byte_count);
        // Prepare the fast loop.
        let mut type_: MachineType = if from_one_byte { MachineType::Uint8() } else { MachineType::Uint16() };
        let mut rep: MachineRepresentation =
            if to_one_byte { machine_representation::kWord8 } else { machine_representation::kWord16 };
        let from_increment: i32 = 1i32.wrapping_shl(ElementsKindToShiftSize(from_kind) as u32);
        let mut to_increment: i32 = 1i32.wrapping_shl(ElementsKindToShiftSize(to_kind) as u32);
        rt::local!(current_to_offset, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            current_to_offset,
            to_offset,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _current_to_offset = rt::guard(current_to_offset);
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[current_to_offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        let mut to_index_constant: i32 = 0;
        let mut from_index_constant: i32 = 0;
        let mut index_same = from_encoding == to_encoding
            && (from_index.to_Node_ptr() == to_index.to_Node_ptr()
                || (CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<IntPtrT>(from_index),
                    &raw mut from_index_constant,
                ) && CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<IntPtrT>(to_index),
                    &raw mut to_index_constant,
                ) && from_index_constant == to_index_constant));
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_5bf04(
                t_1.p(),
                StringBuiltinsAssembler_CopyStringCharacters_Lambda::<RawPtrT> {
                    type_: &raw mut type_,
                    from_string: &raw mut from_string,
                    this_: this,
                    rep: &raw mut rep,
                    to_string: &raw mut to_string,
                    index_same: &raw mut index_same,
                    current_to_offset,
                    to_increment: &raw mut to_increment,
                    _of: std::marker::PhantomData,
                },
            );
            CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                this as *mut CodeStubAssembler,
                &raw const vars,
                from_offset,
                limit_offset,
                t_1.live(),
                from_increment,
                CodeStubAssembler::kLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
    }

    pub unsafe fn CopyStringCharacters_String_(
        this: *mut Self,
        mut from_string: TNode<String_>,
        mut to_string: TNode<String_>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        from_encoding: String__Encoding,
        to_encoding: String__Encoding,
    ) {
        // from_string could be either a String or a RawPtrT in the case we pass in
        // faked sequential strings when handling external subject strings.
        let from_one_byte = from_encoding == String_::ONE_BYTE_ENCODING;
        let to_one_byte = to_encoding == String_::ONE_BYTE_ENCODING;
        CodeAssembler::Comment_i8_array_ref_c23a(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"CopyStringCharacters ".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9ee45.p() }),
            ),
            if from_one_byte {
                c"ONE_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            } else {
                c"TWO_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            },
            c" -> ".as_ptr() as *const [i8; 5],
            if to_one_byte {
                c"ONE_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            } else {
                c"TWO_BYTE_ENCODING".as_ptr() as *const [i8; 18]
            },
        );
        let from_kind: ElementsKind = if from_one_byte { UINT8_ELEMENTS } else { UINT16_ELEMENTS };
        let to_kind: ElementsKind = if to_one_byte { UINT8_ELEMENTS } else { UINT16_ELEMENTS };
        let header_size = SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag);
        let from_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            from_index,
            from_kind,
            header_size,
        );
        let to_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            to_index,
            to_kind,
            header_size,
        );
        let byte_count = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            character_count,
            from_kind,
            0,
        );
        let limit_offset =
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, from_offset, byte_count);
        // Prepare the fast loop.
        let mut type_: MachineType = if from_one_byte { MachineType::Uint8() } else { MachineType::Uint16() };
        let mut rep: MachineRepresentation =
            if to_one_byte { machine_representation::kWord8 } else { machine_representation::kWord16 };
        let from_increment: i32 = 1i32.wrapping_shl(ElementsKindToShiftSize(from_kind) as u32);
        let mut to_increment: i32 = 1i32.wrapping_shl(ElementsKindToShiftSize(to_kind) as u32);
        rt::local!(current_to_offset, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            current_to_offset,
            to_offset,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _current_to_offset = rt::guard(current_to_offset);
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[current_to_offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        let mut to_index_constant: i32 = 0;
        let mut from_index_constant: i32 = 0;
        let mut index_same = from_encoding == to_encoding
            && (from_index.to_Node_ptr() == to_index.to_Node_ptr()
                || (CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<IntPtrT>(from_index),
                    &raw mut from_index_constant,
                ) && CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<IntPtrT>(to_index),
                    &raw mut to_index_constant,
                ) && from_index_constant == to_index_constant));
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_2022b(
                t_1.p(),
                StringBuiltinsAssembler_CopyStringCharacters_Lambda::<String_> {
                    type_: &raw mut type_,
                    from_string: &raw mut from_string,
                    this_: this,
                    rep: &raw mut rep,
                    to_string: &raw mut to_string,
                    index_same: &raw mut index_same,
                    current_to_offset,
                    to_increment: &raw mut to_increment,
                    _of: std::marker::PhantomData,
                },
            );
            CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                this as *mut CodeStubAssembler,
                &raw const vars,
                from_offset,
                limit_offset,
                t_1.live(),
                from_increment,
                CodeStubAssembler::kLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_CopyStringCharacters_Lambda<T> {
    pub type_: *mut MachineType,
    pub from_string: *mut TNode<T>,
    pub this_: *mut StringBuiltinsAssembler,
    pub rep: *mut MachineRepresentation,
    pub to_string: *mut TNode<String_>,
    pub index_same: *mut bool,
    pub current_to_offset: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub to_increment: *mut i32,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StringBuiltinsAssembler_CopyStringCharacters_Lambda<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        let value = CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            *(*this).type_,
            (*(*this).from_string).to_Node_ptr(),
            offset.to_Node_ptr(),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            *(*this).rep,
            (*(*this).to_string).to_Node_ptr(),
            (if *(*this).index_same {
                offset
            } else {
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).current_to_offset)
            })
            .to_Node_ptr(),
            value,
        );
        if !*(*this).index_same {
            CodeStubAssembler::Increment_IntPtrT(
                (*this).this_ as *mut CodeStubAssembler,
                (*this).current_to_offset,
                *(*this).to_increment,
            );
        }
    }
}

impl StringBuiltinsAssembler {
    // LINT.ThenChange(/src/builtins/builtins-string-tsa-inl.h)

    /// A wrapper around CopyStringCharacters which determines the correct string
    /// encoding, allocates a corresponding sequential string, and then copies the
    /// given character range using CopyStringCharacters.
    /// |from_string| must be a sequential string.
    /// 0 <= |from_index| <= |from_index| + |character_count| < from_string.length.
    /// |character_count| > 0.
    pub unsafe fn AllocAndCopyStringCharacters_RawPtrT(
        this: *mut Self,
        mut from: TNode<RawPtrT>,
        mut tagged_source: TNode<String_>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        mut if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode<String_> {
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(one_byte_sequential, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            one_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _one_byte_sequential = rt::guard(one_byte_sequential);
        rt::local!(two_byte_sequential, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            two_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _two_byte_sequential = rt::guard(two_byte_sequential);
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let bail_if_source_transitioned = StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<RawPtrT> {
            this_: this,
            tagged_source: &raw mut tagged_source,
            if_bailout: &raw mut if_bailout,
            _of: std::marker::PhantomData,
        };
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            branch_hint::kNone,
        );
        // The subject string is a sequential one-byte string.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, one_byte_sequential);
        let result = TNode::<String_>::new_T::<SeqOneByteString>(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<RawPtrT>::internal_call_const_9eb0f(
            &raw const bail_if_source_transitioned,
        );
        Self::CopyStringCharacters_RawPtrT(
            this,
            from,
            result,
            from_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            character_count,
            String_::ONE_BYTE_ENCODING,
            String_::ONE_BYTE_ENCODING,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(var_result, result);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        // The subject string is a sequential two-byte string.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                this as *mut CodeStubAssembler,
                from_index,
                UINT16_ELEMENTS,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag),
            );
            let end_offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                start_offset,
                CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    character_count,
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                end_offset,
                CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 8),
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            rt::local!(var_cursor, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_cursor,
                start_offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_cursor = rt::guard(var_cursor);
            let raw_from = from;
            rt::local!(first_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                first_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _first_loop = rt::guard(first_loop);
            rt::local!(second_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                second_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _second_loop = rt::guard(second_loop);
            rt::local!(twobyte, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                twobyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _twobyte = rt::guard(twobyte);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(start_offset),
                    TNode::<WordT>::new_T::<IntPtrT>(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, first_loop);
            let chunk = CodeAssembler::RawPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                raw_from,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
            );
            let c1 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
            ));
            let c2 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    2,
                )),
            ));
            let mut bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, c1, c2);
            let c3 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    4,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c3);
            let c4 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    6,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c4);
            let c5 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    8,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c5);
            let c6 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    10,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c6);
            let c7 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    12,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c7);
            let c8 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    14,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c8);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(bits),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                twobyte,
                goto_hint::kNone,
            );
            CodeStubAssembler::Increment_IntPtrT(
                this as *mut CodeStubAssembler,
                var_cursor,
                (8 * size_of::<u16>()) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor)),
                    TNode::<WordT>::new_T::<IntPtrT>(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, second_loop);
            rt::local!(var_bits, TypedCodeAssemblerVariable<Uint32T>);
            TypedCodeAssemblerVariable::<Uint32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
                var_bits,
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_bits = rt::guard(var_bits);
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_bits as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            rt::local!(one_char_loop, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_9cac4(
                one_char_loop,
                StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087::<RawPtrT> {
                    from: &raw mut from,
                    this_: this,
                    var_bits,
                    _of: std::marker::PhantomData,
                },
            );
            let _one_char_loop = rt::guard(one_char_loop);
            CodeStubAssembler::internal_BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TypedC_d8a8e(
                this as *mut CodeStubAssembler,
                &raw const vars,
                var_cursor,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_bits)),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                twobyte,
                goto_hint::kNone,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode::<String_>::new_T::<SeqOneByteString>(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<RawPtrT>::internal_call_const_9eb0f(
                &raw const bail_if_source_transitioned,
            );
            Self::CopyStringCharacters_RawPtrT(
                this,
                from,
                result,
                from_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                character_count,
                String_::TWO_BYTE_ENCODING,
                String_::ONE_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String_>::op_assign(var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, twobyte);
            let result = TNode::<String_>::new_T::<SeqTwoByteString>(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<RawPtrT>::internal_call_const_9eb0f(
                &raw const bail_if_source_transitioned,
            );
            Self::CopyStringCharacters_RawPtrT(
                this,
                from,
                result,
                from_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                character_count,
                String_::TWO_BYTE_ENCODING,
                String_::TWO_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String_>::op_assign(var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::<String_>::value(var_result)
    }

    pub unsafe fn AllocAndCopyStringCharacters_String_(
        this: *mut Self,
        mut from: TNode<String_>,
        mut tagged_source: TNode<String_>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        mut if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode<String_> {
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(one_byte_sequential, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            one_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _one_byte_sequential = rt::guard(one_byte_sequential);
        rt::local!(two_byte_sequential, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            two_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _two_byte_sequential = rt::guard(two_byte_sequential);
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let bail_if_source_transitioned = StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<String_> {
            this_: this,
            tagged_source: &raw mut tagged_source,
            if_bailout: &raw mut if_bailout,
            _of: std::marker::PhantomData,
        };
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            branch_hint::kNone,
        );
        // The subject string is a sequential one-byte string.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, one_byte_sequential);
        let result = TNode::<String_>::new_T::<SeqOneByteString>(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<String_>::internal_call_const_b7adc(
            &raw const bail_if_source_transitioned,
        );
        Self::CopyStringCharacters_String_(
            this,
            from,
            result,
            from_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            character_count,
            String_::ONE_BYTE_ENCODING,
            String_::ONE_BYTE_ENCODING,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(var_result, result);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        // The subject string is a sequential two-byte string.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                this as *mut CodeStubAssembler,
                from_index,
                UINT16_ELEMENTS,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag),
            );
            let end_offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                start_offset,
                CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    character_count,
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                end_offset,
                CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 8),
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            rt::local!(var_cursor, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_cursor,
                start_offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_cursor = rt::guard(var_cursor);
            let raw_from = CodeAssembler::ReinterpretCast::<RawPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::BitcastTaggedToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Object>::new_T::<String_>(from),
                )
                .to_Node_ptr(),
            );
            rt::local!(first_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                first_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _first_loop = rt::guard(first_loop);
            rt::local!(second_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                second_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _second_loop = rt::guard(second_loop);
            rt::local!(twobyte, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                twobyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _twobyte = rt::guard(twobyte);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(start_offset),
                    TNode::<WordT>::new_T::<IntPtrT>(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, first_loop);
            let chunk = CodeAssembler::RawPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                raw_from,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
            );
            let c1 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
            ));
            let c2 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    2,
                )),
            ));
            let mut bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, c1, c2);
            let c3 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    4,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c3);
            let c4 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    6,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c4);
            let c5 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    8,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c5);
            let c6 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    10,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c6);
            let c7 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    12,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c7);
            let c8 = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    14,
                )),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c8);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(bits),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                twobyte,
                goto_hint::kNone,
            );
            CodeStubAssembler::Increment_IntPtrT(
                this as *mut CodeStubAssembler,
                var_cursor,
                (8 * size_of::<u16>()) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor)),
                    TNode::<WordT>::new_T::<IntPtrT>(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, second_loop);
            rt::local!(var_bits, TypedCodeAssemblerVariable<Uint32T>);
            TypedCodeAssemblerVariable::<Uint32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
                var_bits,
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_bits = rt::guard(var_bits);
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_bits as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            rt::local!(one_char_loop, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_2c2a8(
                one_char_loop,
                StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087::<String_> {
                    from: &raw mut from,
                    this_: this,
                    var_bits,
                    _of: std::marker::PhantomData,
                },
            );
            let _one_char_loop = rt::guard(one_char_loop);
            CodeStubAssembler::internal_BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TypedC_d8a8e(
                this as *mut CodeStubAssembler,
                &raw const vars,
                var_cursor,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_bits)),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                twobyte,
                goto_hint::kNone,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode::<String_>::new_T::<SeqOneByteString>(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<String_>::internal_call_const_b7adc(
                &raw const bail_if_source_transitioned,
            );
            Self::CopyStringCharacters_String_(
                this,
                from,
                result,
                from_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                character_count,
                String_::TWO_BYTE_ENCODING,
                String_::ONE_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String_>::op_assign(var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, twobyte);
            let result = TNode::<String_>::new_T::<SeqTwoByteString>(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007::<String_>::internal_call_const_b7adc(
                &raw const bail_if_source_transitioned,
            );
            Self::CopyStringCharacters_String_(
                this,
                from,
                result,
                from_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                character_count,
                String_::TWO_BYTE_ENCODING,
                String_::TWO_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String_>::op_assign(var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::<String_>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007<T> {
    pub this_: *mut StringBuiltinsAssembler,
    pub tagged_source: *mut TNode<String_>,
    pub if_bailout: *mut *mut CodeAssemblerLabel,
    pub _of: std::marker::PhantomData<T>,
}

impl StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007<RawPtrT> {
    #[inline]
    pub unsafe fn internal_call_const_9eb0f(this: *const Self) {
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsExternalStringMap(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<String_>(*(*this).tagged_source),
                ),
            )),
            *(*this).if_bailout,
            goto_hint::kNone,
        );
    }
}

impl StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2007<String_> {
    #[inline]
    pub unsafe fn internal_call_const_b7adc(this: *const Self) {
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSequentialString(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(*(*this).tagged_source),
            )),
            *(*this).if_bailout,
            goto_hint::kNone,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087<T> {
    pub from: *mut TNode<T>,
    pub this_: *mut StringBuiltinsAssembler,
    pub var_bits: *mut TypedCodeAssemblerVariable<Uint32T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        let c = TNode::<Uint32T>::new_T::<Uint16T>(CodeAssembler::Load_Uint16T_TNode_WordT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*(*this).from).to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(offset),
        ));
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            (*this).var_bits,
            CodeAssembler::Word32Or_TNode_Uint32T(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Uint32T>::value((*this).var_bits),
                c,
            ),
        );
    }
}

impl StringBuiltinsAssembler {
    /// Return a new string object which holds a substring containing the range
    /// [from,to[ of string.
    /// TODO(v8:9880): Fix implementation to use UintPtrT arguments and drop
    /// IntPtrT version once all callers use UintPtrT version.
    /// TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn SubString(
        this: *mut Self,
        string: TNode<String_>,
        from: TNode<IntPtrT>,
        to: TNode<IntPtrT>,
    ) -> TNode<String_> {
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(to_direct, ToDirectStringAssembler);
        ToDirectStringAssembler::ctor(
            to_direct,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            string,
            <Flags<u32>>::base_new_fa6b1(),
        );
        let _to_direct = rt::guard(to_direct);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _runtime = rt::guard(runtime);
        let substr_length = CodeAssembler::IntPtrSub_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, to, from);
        let string_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string);
        // Begin dispatching based on substring length.

        rt::local!(original_string_or_invalid_length, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            original_string_or_invalid_length,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _original_string_or_invalid_length = rt::guard(original_string_or_invalid_length);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(substr_length),
                TNode::<WordT>::new_T::<IntPtrT>(string_length),
            )),
            original_string_or_invalid_length,
            goto_hint::kNone,
        );
        // A real substring (substr_length < string_length).
        rt::local!(empty, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(empty, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _empty = rt::guard(empty);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(substr_length),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            empty,
            goto_hint::kNone,
        );
        rt::local!(single_char, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            single_char,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _single_char = rt::guard(single_char);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(substr_length),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    1,
                )),
            )),
            single_char,
            goto_hint::kNone,
        );
        // Deal with different string types: update the index if necessary
        // and extract the underlying string.

        let direct_string = ToDirectStringAssembler::TryToDirect(to_direct, runtime);
        let offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            from,
            ToDirectStringAssembler::offset(to_direct),
        );
        let is_one_byte = ToDirectStringAssembler::IsOneByte(to_direct);
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        rt::local!(external_string, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            external_string,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _external_string = rt::guard(external_string);
        if FlagValues::string_slices.to_bool() {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            // Short slice.  Copy instead of slicing.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(substr_length),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        SlicedString::kMinLength as isize,
                    )),
                )),
                next,
                goto_hint::kNone,
            );
            // Allocate new sliced string.
            rt::local!(one_byte_slice, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                one_byte_slice,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _one_byte_slice = rt::guard(one_byte_slice);
            rt::local!(two_byte_slice, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                two_byte_slice,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _two_byte_slice = rt::guard(two_byte_slice);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_one_byte),
                one_byte_slice,
                two_byte_slice,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, one_byte_slice);
            TypedCodeAssemblerVariable::<String_>::op_assign(
                var_result,
                CodeStubAssembler::AllocateSlicedOneByteString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            substr_length,
                        )),
                    ),
                    direct_string,
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, offset),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, two_byte_slice);
            TypedCodeAssemblerVariable::<String_>::op_assign(
                var_result,
                CodeStubAssembler::AllocateSlicedTwoByteString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            substr_length,
                        )),
                    ),
                    direct_string,
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, offset),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(ToDirectStringAssembler::is_external(to_direct)),
            external_string,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            Self::AllocAndCopyStringCharacters_String_(
                this,
                direct_string,
                direct_string,
                is_one_byte,
                offset,
                substr_length,
                runtime,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        // Handle external string.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, external_string);
        let fake_sequential_string = ToDirectStringAssembler::PointerToString(to_direct, runtime);
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            Self::AllocAndCopyStringCharacters_RawPtrT(
                this,
                fake_sequential_string,
                direct_string,
                is_one_byte,
                offset,
                substr_length,
                runtime,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, empty);
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(CodeStubAssembler::EmptyStringConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        // Substrings of length 1 are generated through CharCodeAt and FromCharCode.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, single_char);
        let char_code = CodeStubAssembler::StringCharCodeAt(
            this as *mut CodeStubAssembler,
            string,
            CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(from)),
        );
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(this as *mut CodeStubAssembler, char_code),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, original_string_or_invalid_length);
        // Equal length - check if {from, to} == {0, str.length}.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(from),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            runtime,
            goto_hint::kNone,
        );
        // Return the original string (substr_length == string_length).
        TypedCodeAssemblerVariable::<String_>::op_assign(var_result, string);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        // Fall back to a runtime call.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime);
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_1410::<String_, Smi, Smi>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringSubstring,
                    TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    string,
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, from),
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, to),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::<String_>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StringBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringBuiltinsAssembler) { StringBuiltinsAssembler::dtor(this) }
}

impl StringBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn SubString_TNode_UintPtrT(
        this: *mut Self,
        string: TNode<String_>,
        from: TNode<UintPtrT>,
        to: TNode<UintPtrT>,
    ) -> TNode<String_> {
        Self::SubString(
            this,
            string,
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(from)),
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(to)),
        )
    }
}

pub type StringBuiltinsAssembler_StringComparison = i32;
pub mod string_builtins_assembler_string_comparison {
    pub const kLessThan: i32 = 0;
    pub const kLessThanOrEqual: i32 = 1;
    pub const kGreaterThan: i32 = 2;
    pub const kGreaterThanOrEqual: i32 = 3;
    pub const kCompare: i32 = 4;
}

impl StringBuiltinsAssembler {
    #[inline]
    pub unsafe fn SmiIsNegative(this: *mut Self, value: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::SmiLessThan(
            this as *mut CodeStubAssembler,
            value,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        )
    }
}
