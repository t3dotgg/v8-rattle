// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string-gen.cc, src/builtins/builtins-string-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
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
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_12ddf, __Cr_function_fn_2a477, __Cr_function_fn_8e18e, __Cr_function_fn_dc6de,
    __Cr_function_fn_f2c15,
};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_DescriptorIndexNameValue, optional_TNode_AllocationSite, optional_TNode_Map,
};
use crate::src::builtins::copies::lib::__utility::pair::{
    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519,
    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_e2ba4,
    __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8,
    __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_cd026,
    __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_407df,
    make_pair_MachineType_ref_8939, make_pair_MachineType_ref_8f42, make_pair_MachineType_ref_a461,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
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
use crate::src::builtins::copies::src::base::flags::{
    Flags_AllocationFlag_u8, base_Flags_Flag_u32_4ebe6, base_Flags_Flag_u32_94056,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_JSAnyNotSmi, TNode_NativeContext, TNode_ReadOnly_Map, TNode_Union_Smi_Context,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_HeapObject_1,
    CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_Number_1,
    CodeAssembler_CheckedNode_Object_1, CodeAssembler_CheckedNode_String__1, TypedCodeAssemblerVariable_Int32T,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_JSArray, TypedCodeAssemblerVariable_String_,
    TypedCodeAssemblerVariable_Uint32T,
};
use crate::src::builtins::copies::src::zone::zone_containers::ZoneVector_CodeAssemblerVariable_ptr;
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
    TNode_0ae0, TNode_BoolT, TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_HeapObject, TNode_Int32T,
    TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArray, TNode_JSObject, TNode_Map, TNode_MaybeObject,
    TNode_Number, TNode_Object, TNode_RawPtrT, TNode_Smi, TNode_String_, TNode_Uint32T, TNode_UintPtrT, TNode_Word32T,
    TNode_Word64T, TNode_WordT,
};
use crate::src::common::globals::{UnicodeEncoding, branch_hint, goto_hint, kMaxUInt32, kTaggedSize, unicode_encoding};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_RawPtrT, check_bounds,
};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_64ad2, __Cr_function_fn_67017, __Cr_function_fn_b4b16,
};
use crate::src::copies::lib::__optional::optional::optional_MachineType;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{Handle_Name, Handle_Symbol};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    ElementsKind, ElementsKindToShiftSize, PACKED_ELEMENTS, UINT16_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::instance_type::{
    SEQ_TWO_BYTE_STRING_TYPE, kConsStringTag, kExternalStringTag, kInternalizedTag, kIsIndirectStringMask,
    kIsNotInternalizedMask, kOneByteStringTag, kSeqOneByteStringTag, kSeqStringTag, kSeqTwoByteStringTag,
    kStringEncodingMask, kStringRepresentationAndEncodingMask, kStringRepresentationMask, kThinStringTag,
    kThinStringTagBit, kTwoByteStringTag, kUncachedExternalStringMask,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::name::Name;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::string::{
    ConsString, SeqOneByteString, SeqTwoByteString, SlicedString, String_, String__Encoding, ThinString,
};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

impl StringBuiltinsAssembler {
    pub unsafe fn DirectStringData(
        this: *mut Self,
        string: TNode_String_,
        string_instance_type: TNode_Word32T,
    ) -> TNode_RawPtrT {
        let mut var_data = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor(&raw mut var_data, &raw mut (*this).base.base_CodeAssembler);
        let _var_data = rt::guard(&raw mut var_data);
        let mut if_sequential = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_sequential = rt::guard(&raw mut if_sequential);
        let mut if_external = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_external,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_external = rt::guard(&raw mut if_external);
        let mut if_join = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_join,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_join = rt::guard(&raw mut if_join);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    string_instance_type,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kStringRepresentationMask as i32,
                    )),
                ),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kSeqStringTag as i32,
                )),
            )),
            &raw mut if_sequential,
            &raw mut if_external,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_sequential);
        TypedCodeAssemblerVariable_RawPtrT::op_assign(
            &raw mut var_data,
            CodeAssembler::RawPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::ReinterpretCast_RawPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::BitcastTaggedToWord(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Object::new_String_(string),
                    )
                    .to_Node_ptr(),
                ),
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag) as isize,
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_external);
        TypedCodeAssemblerVariable_RawPtrT::op_assign(
            &raw mut var_data,
            CodeStubAssembler::LoadExternalStringResourceDataPtr(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_String__1::to_TNode_ExternalString_ExternalString(
                    &mut CodeAssembler::Cast_String_(
                        &raw mut (*this).base.base_CodeAssembler,
                        string,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_join);
        TypedCodeAssemblerVariable_RawPtrT::value(&raw const var_data)
    }

    pub unsafe fn CallSearchStringRaw_const_u8_const_u8(
        this: *mut Self,
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        let result = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_0e36(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                optional_MachineType::new_MachineType_ref_0(type_intptr),
                make_pair_MachineType_ref_a461(type_ptr, isolate_ptr),
                make_pair_MachineType_ref_8939(type_ptr, subject_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, subject_length),
                make_pair_MachineType_ref_8939(type_ptr, search_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, search_length),
                make_pair_MachineType_ref_8f42(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn CallSearchStringRaw_const_u8_const_u16(
        this: *mut Self,
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        let result = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_0e36(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                optional_MachineType::new_MachineType_ref_0(type_intptr),
                make_pair_MachineType_ref_a461(type_ptr, isolate_ptr),
                make_pair_MachineType_ref_8939(type_ptr, subject_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, subject_length),
                make_pair_MachineType_ref_8939(type_ptr, search_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, search_length),
                make_pair_MachineType_ref_8f42(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn CallSearchStringRaw_const_u16_const_u8(
        this: *mut Self,
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        let result = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_0e36(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                optional_MachineType::new_MachineType_ref_0(type_intptr),
                make_pair_MachineType_ref_a461(type_ptr, isolate_ptr),
                make_pair_MachineType_ref_8939(type_ptr, subject_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, subject_length),
                make_pair_MachineType_ref_8939(type_ptr, search_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, search_length),
                make_pair_MachineType_ref_8f42(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn CallSearchStringRaw_const_u16_const_u16(
        this: *mut Self,
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        let result = CodeAssembler::UncheckedCast_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_0e36(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                optional_MachineType::new_MachineType_ref_0(type_intptr),
                make_pair_MachineType_ref_a461(type_ptr, isolate_ptr),
                make_pair_MachineType_ref_8939(type_ptr, subject_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, subject_length),
                make_pair_MachineType_ref_8939(type_ptr, search_ptr),
                make_pair_MachineType_ref_8f42(type_intptr, search_length),
                make_pair_MachineType_ref_8f42(type_intptr, start_position),
            ),
        );
        result
    }

    pub unsafe fn SearchOneByteStringInTwoByteString(
        this: *mut Self,
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        search_length: TNode_IntPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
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
        subject_ptr: TNode_RawPtrT,
        subject_length: TNode_IntPtrT,
        search_ptr: TNode_RawPtrT,
        start_position: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
        let subject_start_ptr =
            CodeAssembler::RawPtrAdd(&raw mut (*this).base.base_CodeAssembler, subject_ptr, start_position);
        let search_byte = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint8T(CodeAssembler::Load_Uint8T(
                &raw mut (*this).base.base_CodeAssembler,
                search_ptr.to_Node_ptr(),
            )),
        );
        let search_length = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                subject_length,
                start_position,
            )),
        );
        let memchr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memchr_function(),
        );
        let result_address = CodeAssembler::UncheckedCast_RawPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_d484(
                &raw mut (*this).base.base_CodeAssembler,
                memchr.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::Pointer()),
                __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_cd026(
                    MachineType::Pointer(),
                    subject_start_ptr,
                ),
                __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_e2ba4(
                    MachineType::IntPtr(),
                    search_byte,
                ),
                __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_407df(
                    MachineType::UintPtr(),
                    search_length,
                ),
            ),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_f2c15);
            rt::large_temp!(t_2, __Cr_function_fn_f2c15);
            CodeStubAssembler::Select_IntPtrT(
                this as *mut CodeStubAssembler,
                CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_RawPtrT(result_address),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                ),
                {
                    __Cr_function_fn_f2c15::__Cr_ctor_Lambda_void_Lambda_647_5306d(
                        t_1.p(),
                        StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_124 { this_: this },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_f2c15::__Cr_ctor_Lambda_void_Lambda_647_44855(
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
    pub unsafe fn call(this: *const Self) -> TNode_IntPtrT {
        CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, -1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125 {
    pub this_: *mut StringBuiltinsAssembler,
    pub result_address: TNode_RawPtrT,
    pub subject_start_ptr: TNode_RawPtrT,
    pub start_position: TNode_IntPtrT,
}

impl StringBuiltinsAssembler_SearchOneByteInOneByteString_Lambda_125 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_IntPtrT {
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
        left: TNode_String_,
        right: TNode_String_,
        length: TNode_IntPtrT,
    ) {
        let mut var_left = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_left,
            left,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_left = rt::guard(&raw mut var_left);
        let mut var_right = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_right,
            right,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_right = rt::guard(&raw mut var_right);
        let mut if_equal = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_equal,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_equal = rt::guard(&raw mut if_equal);
        let mut if_notequal = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notequal,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notequal = rt::guard(&raw mut if_notequal);
        let mut if_indirect = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_indirect,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_indirect = rt::guard(&raw mut if_indirect);
        let mut start = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut start,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_left as *mut CodeAssemblerVariable,
                    &raw mut var_right as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _start = rt::guard(&raw mut start);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut start);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut start);
        let lhs = TypedCodeAssemblerVariable_String_::value(&raw const var_left);
        let rhs = TypedCodeAssemblerVariable_String_::value(&raw const var_right);
        let lhs_instance_type =
            CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, TNode_HeapObject::new_String_(lhs));
        let rhs_instance_type =
            CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, TNode_HeapObject::new_String_(rhs));
        Self::StringEqual_Core(
            this,
            lhs,
            TNode_Word32T::new_Uint16T(lhs_instance_type),
            rhs,
            TNode_Word32T::new_Uint16T(rhs_instance_type),
            length,
            &raw mut if_equal,
            &raw mut if_notequal,
            &raw mut if_indirect,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_indirect);
        {
            let mut restart = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                &raw mut restart,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        &raw mut var_left as *mut CodeAssemblerVariable,
                        &raw mut var_right as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _restart = rt::guard(&raw mut restart);
            // Try to unwrap indirect strings, restart the above attempt on success.
            Self::MaybeDerefIndirectStrings(
                this,
                &raw mut var_left,
                TNode_Int32T::new_Uint16T(lhs_instance_type),
                &raw mut var_right,
                TNode_Int32T::new_Uint16T(rhs_instance_type),
                &raw mut restart,
            );
            CodeAssembler::TailCallRuntime_TNode_String__TNode_String_(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kStringEqual,
                TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                lhs,
                rhs,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut restart);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_String_(TypedCodeAssemblerVariable_String_::value(&raw const var_left)),
                    TNode_0ae0::new_String_(TypedCodeAssemblerVariable_String_::value(&raw const var_right)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_19fb8.p() }),
                )),
                &raw mut if_equal,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut start);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_equal);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notequal);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    pub unsafe fn StringEqual_Core(
        this: *mut Self,
        lhs: TNode_String_,
        lhs_instance_type: TNode_Word32T,
        rhs: TNode_String_,
        rhs_instance_type: TNode_Word32T,
        length: TNode_IntPtrT,
        if_equal: *mut CodeAssemblerLabel,
        if_not_equal: *mut CodeAssemblerLabel,
        if_indirect: *mut CodeAssemblerLabel,
    ) {
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = CodeAssembler::Word32Or_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            lhs_instance_type,
            CodeAssembler::Word32Shl_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                rhs_instance_type,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 8)),
            ),
        );
        // Check if both {lhs} and {rhs} are internalized. Since we already know
        // that they're not the same object, they're not equal in that case.
        let kBothInternalizedMask = (kIsNotInternalizedMask | (kIsNotInternalizedMask << 8)) as i32;
        let kBothInternalizedTag = (kInternalizedTag | (kInternalizedTag << 8)) as i32;
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    both_instance_types,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBothInternalizedMask,
                    )),
                ),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothInternalizedTag,
                )),
            )),
            if_not_equal,
            goto_hint::kNone,
        );
        // Check if both {lhs} and {rhs} are direct strings, and that in case of
        // ExternalStrings the data pointer is cached.
        let kBothDirectStringMask = (kIsIndirectStringMask
            | kUncachedExternalStringMask
            | ((kIsIndirectStringMask | kUncachedExternalStringMask) << 8)) as i32;
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    both_instance_types,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBothDirectStringMask,
                    )),
                ),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            if_indirect,
            goto_hint::kNone,
        );
        let mut if_skip_fast_case = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_skip_fast_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_skip_fast_case = rt::guard(&raw mut if_skip_fast_case);
        let mut if_fast_case = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast_case,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_case = rt::guard(&raw mut if_fast_case);
        let mut if_oneonebytestring = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_oneonebytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_oneonebytestring = rt::guard(&raw mut if_oneonebytestring);
        let mut if_twotwobytestring = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_twotwobytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_twotwobytestring = rt::guard(&raw mut if_twotwobytestring);
        let mut if_onetwobytestring = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_onetwobytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_onetwobytestring = rt::guard(&raw mut if_onetwobytestring);
        let mut if_twoonebytestring = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_twoonebytestring,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_twoonebytestring = rt::guard(&raw mut if_twoonebytestring);
        // Dispatch based on the {lhs} and {rhs} string encoding.
        let kBothStringEncodingMask = (kStringEncodingMask | (kStringEncodingMask << 8)) as i32;
        let kBothExternalStringTag: i32 = kExternalStringTag as i32 | ((kExternalStringTag as i32) << 8);
        let kOneOneByteStringTag = (kOneByteStringTag | (kOneByteStringTag << 8)) as i32;
        let kTwoTwoByteStringTag = (kTwoByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let kOneTwoByteStringTag = (kOneByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let masked_instance_types = CodeAssembler::Word32And_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            both_instance_types,
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kBothStringEncodingMask,
            )),
        );
        let both_are_one_byte = TNode_Word32T::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            masked_instance_types,
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kOneOneByteStringTag,
            )),
        ));
        let both_are_two_byte = TNode_Word32T::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            masked_instance_types,
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                kTwoTwoByteStringTag,
            )),
        ));
        // If both strings are not external we know that their payload length is
        // kTagged sized. When they have the same type we can compare in chunks. The
        // padding bytes are set to zero.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Word32T(CodeAssembler::Word32And_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                both_instance_types,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothExternalStringTag,
                )),
            )),
            &raw mut if_skip_fast_case,
            goto_hint::kNone,
        );
        let mut byte_length = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut byte_length,
            length,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _byte_length = rt::guard(&raw mut byte_length);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Word32T(both_are_one_byte),
            &raw mut if_fast_case,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut byte_length,
            CodeAssembler::WordShl_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const byte_length),
                TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    1,
                )),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Word32T(both_are_two_byte),
            &raw mut if_fast_case,
            &raw mut if_skip_fast_case,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_case);
        Self::StringEqual_FastLoop(
            this,
            lhs,
            lhs_instance_type,
            rhs,
            rhs_instance_type,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const byte_length),
            if_equal,
            if_not_equal,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_skip_fast_case);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Word32T(both_are_one_byte),
            &raw mut if_oneonebytestring,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Word32T(both_are_two_byte),
            &raw mut if_twotwobytestring,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                masked_instance_types,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kOneTwoByteStringTag,
                )),
            )),
            &raw mut if_onetwobytestring,
            &raw mut if_twoonebytestring,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_oneonebytestring);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_twotwobytestring);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_onetwobytestring);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_twoonebytestring);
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
        lhs: TNode_String_,
        lhs_instance_type: TNode_Word32T,
        rhs: TNode_String_,
        rhs_instance_type: TNode_Word32T,
        byte_length: TNode_IntPtrT,
        if_equal: *mut CodeAssemblerLabel,
        mut if_not_equal: *mut CodeAssemblerLabel,
    ) {
        let lhs_data = Self::DirectStringData(this, lhs, lhs_instance_type);
        let rhs_data = Self::DirectStringData(this, rhs, rhs_instance_type);
        let kChunk: i32 = kTaggedSize;
        // Round up the byte_length to `ceiling(length / kChunk) * kChunk`
        let rounded_up_len = CodeAssembler::UncheckedCast_IntPtrT_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordAnd(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::UncheckedCast_WordT_IntPtrT(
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
                CodeAssembler::UncheckedCast_WordT_IntPtrT(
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
        let mut rhs_ptr = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor_TNode_RawPtrT(
            &raw mut rhs_ptr,
            rhs_data,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _rhs_ptr = rt::guard(&raw mut rhs_ptr);
        let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut rhs_ptr as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        if kChunk == ElementSizeInBytes(machine_representation::kWord64) {
            {
                rt::large_temp!(t_1, __Cr_function_fn_8e18e);
                __Cr_function_fn_8e18e::__Cr_ctor_Lambda_void_Lambda_647_69635(
                    t_1.p(),
                    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338 {
                        this_: this,
                        rhs_ptr: &raw mut rhs_ptr,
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
                rt::large_temp!(t_2, __Cr_function_fn_8e18e);
                __Cr_function_fn_8e18e::__Cr_ctor_Lambda_void_Lambda_647_0a85c(
                    t_2.p(),
                    StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351 {
                        this_: this,
                        rhs_ptr: &raw mut rhs_ptr,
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
    pub rhs_ptr: *mut TypedCodeAssemblerVariable_RawPtrT,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_338 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode_RawPtrT) {
        let lhs_value = TNode_Word64T::new_Uint64T(CodeAssembler::Load_Uint64T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            lhs_ptr.to_Node_ptr(),
        ));
        let rhs_value = TNode_Word64T::new_Uint64T(CodeAssembler::Load_Uint64T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_RawPtrT::value((*this).rhs_ptr).to_Node_ptr(),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word64NotEqual(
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
    pub rhs_ptr: *mut TypedCodeAssemblerVariable_RawPtrT,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_StringEqual_FastLoop_Lambda_351 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode_RawPtrT) {
        let lhs_value = TNode_Word32T::new_Uint32T(CodeAssembler::Load_Uint32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            lhs_ptr.to_Node_ptr(),
        ));
        let rhs_value = TNode_Word32T::new_Uint32T(CodeAssembler::Load_Uint32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_RawPtrT::value((*this).rhs_ptr).to_Node_ptr(),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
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
        lhs: TNode_String_,
        lhs_instance_type: TNode_Word32T,
        mut lhs_type: MachineType,
        rhs: TNode_String_,
        rhs_instance_type: TNode_Word32T,
        mut rhs_type: MachineType,
        length: TNode_IntPtrT,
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
                TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    ElementSizeLog2Of(lhs_type.representation()) as isize,
                )),
            ),
        );
        let mut rhs_ptr = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor_TNode_RawPtrT(
            &raw mut rhs_ptr,
            rhs_data,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _rhs_ptr = rt::guard(&raw mut rhs_ptr);
        let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut rhs_ptr as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        {
            rt::large_temp!(t_1, __Cr_function_fn_8e18e);
            __Cr_function_fn_8e18e::__Cr_ctor_Lambda_void_Lambda_647_4e1fc(
                t_1.p(),
                StringBuiltinsAssembler_StringEqual_Loop_Lambda {
                    this_: this,
                    lhs_type: &raw mut lhs_type,
                    rhs_type: &raw mut rhs_type,
                    rhs_ptr: &raw mut rhs_ptr,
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
    pub rhs_ptr: *mut TypedCodeAssemblerVariable_RawPtrT,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_StringEqual_Loop_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode_RawPtrT) {
        let lhs_value = CodeAssembler::UncheckedCast_Word32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *(*this).lhs_type,
                lhs_ptr.to_Node_ptr(),
            ),
        );
        let rhs_value = CodeAssembler::UncheckedCast_Word32T(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                *(*this).rhs_type,
                TypedCodeAssemblerVariable_RawPtrT::value((*this).rhs_ptr).to_Node_ptr(),
            ),
        );
        // Check if the characters match.
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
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
    pub unsafe fn StringFromSingleUTF16EncodedCodePoint(this: *mut Self, codepoint: TNode_Int32T) -> TNode_String_ {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_result,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::EmptyStringConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        let mut if_isword16 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_isword16,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_isword16 = rt::guard(&raw mut if_isword16);
        let mut if_isword32 = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_isword32,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_isword32 = rt::guard(&raw mut if_isword32);
        let mut return_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(&raw mut return_result);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(codepoint),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0x10000,
                )),
            )),
            &raw mut if_isword16,
            &raw mut if_isword32,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isword16);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(
                this as *mut CodeStubAssembler,
                CodeAssembler::UncheckedCast_Uint16T_Int32T(&raw mut (*this).base.base_CodeAssembler, codepoint),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_isword32);
        let value = CodeStubAssembler::AllocateSeqTwoByteString(
            this as *mut CodeStubAssembler,
            2,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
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
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, value);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_result);
        TypedCodeAssemblerVariable_String_::value(&raw const var_result)
    }

    pub unsafe fn AllocateConsString(
        this: *mut Self,
        length: TNode_Uint32T,
        left: TNode_String_,
        right: TNode_String_,
    ) -> TNode_String_ {
        // Added string can be a cons string.
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Allocating ConsString".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62fa5.p() }),
            ),
        );
        let mut first = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut first,
            left,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _first = rt::guard(&raw mut first);
        let left_instance_type = TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_String_(left),
        ));
        let mut handle_right = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut handle_right,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _handle_right = rt::guard(&raw mut handle_right);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(left_instance_type),
                kThinStringTagBit,
            )),
            &raw mut handle_right,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut first,
            CodeStubAssembler::LoadObjectField_String_(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(left),
                offset_of!(ThinString, actual_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut handle_right);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut handle_right);
        let mut second = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut second,
            right,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _second = rt::guard(&raw mut second);
        let right_instance_type = TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_String_(right),
        ));
        let mut allocate = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocate,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate = rt::guard(&raw mut allocate);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Int32T(right_instance_type),
                kThinStringTagBit,
            )),
            &raw mut allocate,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut second,
            CodeStubAssembler::LoadObjectField_String_(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(right),
                offset_of!(ThinString, actual_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut allocate);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut allocate);
        // Determine the resulting ConsString map to use depending on whether
        // any of {left} or {right} has two byte encoding.
        let combined_instance_type = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            left_instance_type,
            right_instance_type,
        );
        let result_map: TNode_Map = {
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::large_temp!(t_2, __Cr_function_fn_64ad2);
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::Select_Object(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(combined_instance_type),
                        kStringEncodingMask,
                    ),
                    {
                        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_a41ec(
                            t_1.p(),
                            internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_34233 { this_: this },
                        );
                        t_1.live()
                    },
                    {
                        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_3da16(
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
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(this as *mut CodeStubAssembler, result, result_map);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Uint32T(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, base.length_) as i32,
            length,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Int32T(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, base.base.raw_hash_field_) as i32,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, Name::kEmptyHashField),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_String_(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, first_) as i32,
            TypedCodeAssemblerVariable_String_::value(&raw const first),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_String_(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, second_) as i32,
            TypedCodeAssemblerVariable_String_::value(&raw const second),
        );
        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_String__String_(&mut CodeAssembler::Cast_HeapObject(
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
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_Map {
        CodeStubAssembler::ConsOneByteStringMapConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

impl internal_StringBuiltinsAssembler_AllocateConsString_Lambda_468_5be5b {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_Map {
        CodeStubAssembler::ConsTwoByteStringMapConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn StringAdd(
        this: *mut Self,
        context: TNode_Union_Smi_Context,
        left: TNode_String_,
        right: TNode_String_,
    ) -> TNode_String_ {
        let mut result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor(&raw mut result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut check_right = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut check_right,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_right = rt::guard(&raw mut check_right);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut cons = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut cons,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _cons = rt::guard(&raw mut cons);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let left_length = CodeStubAssembler::LoadStringLengthAsWord32(this as *mut CodeStubAssembler, left);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(left_length),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut check_right,
            goto_hint::kLabel,
        );
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut result, right);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_right);
        let right_length = CodeStubAssembler::LoadStringLengthAsWord32(this as *mut CodeStubAssembler, right);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(right_length),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut cons,
            goto_hint::kLabel,
        );
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut result, left);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut cons);
        {
            let new_length =
                CodeAssembler::Uint32Add(&raw mut (*this).base.base_CodeAssembler, left_length, right_length);
            // If new length is greater than String::kMaxLength, goto runtime to
            // throw. Note: we also need to invalidate the string length protector, so
            // can't just throw here directly.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(new_length),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        String_::kMaxLength,
                    )),
                )),
                &raw mut runtime,
                goto_hint::kFallthrough,
            );
            let mut var_left = rt::room!(TypedCodeAssemblerVariable_String_);
            TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
                &raw mut var_left,
                left,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_left = rt::guard(&raw mut var_left);
            let mut var_right = rt::room!(TypedCodeAssemblerVariable_String_);
            TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
                &raw mut var_right,
                right,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_right = rt::guard(&raw mut var_right);
            let mut non_cons = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                &raw mut non_cons,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        &raw mut var_left as *mut CodeAssemblerVariable,
                        &raw mut var_right as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_cons = rt::guard(&raw mut non_cons);
            let mut slow = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut slow,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _slow = rt::guard(&raw mut slow);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(new_length),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        ConsString::kMinLength,
                    )),
                )),
                &raw mut non_cons,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut result,
                Self::AllocateConsString(
                    this,
                    new_length,
                    TypedCodeAssemblerVariable_String_::value(&raw const var_left),
                    TypedCodeAssemblerVariable_String_::value(&raw const var_right),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut non_cons);
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"Full string concatenate".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_da11e.p() }),
                ),
            );
            let left_instance_type = TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(TypedCodeAssemblerVariable_String_::value(&raw const var_left)),
            ));
            let right_instance_type = TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(TypedCodeAssemblerVariable_String_::value(&raw const var_right)),
            ));
            // Check if both strings are sequential.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Word32Or_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        left_instance_type,
                        right_instance_type,
                    )),
                    kStringRepresentationMask,
                )),
                &raw mut slow,
                goto_hint::kNone,
            );
            let word_left_length = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(left_length),
                )),
            );
            let word_right_length = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(right_length),
                )),
            );
            // Allocating the result string below may trigger a GC that internalizes
            // {var_left} or {var_right} in place, turning a sequential string into a
            // ThinString. The copies below read them with their (now stale) sequential
            // layout, so re-check after the allocation and fall back to the runtime
            // (which handles any representation) if either transitioned. {result} is
            // only committed once the check passes, so the bailout leaves it unbound
            // like the other paths to {runtime}.
            let bail_if_not_sequential = StringBuiltinsAssembler_StringAdd_Lambda {
                this_: this,
                var_left: &raw mut var_left,
                runtime: &raw mut runtime,
                var_right: &raw mut var_right,
            };
            let mut two_byte = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut two_byte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _two_byte = rt::guard(&raw mut two_byte);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        left_instance_type,
                        right_instance_type,
                    )),
                    kStringEncodingMask,
                )),
                &raw mut two_byte,
                goto_hint::kNone,
            );
            // One-byte sequential string case
            let one_byte_result = TNode_String_::new_SeqOneByteString(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    new_length,
                ),
            );
            StringBuiltinsAssembler_StringAdd_Lambda::call(&raw const bail_if_not_sequential);
            TypedCodeAssemblerVariable_String_::op_assign(&raw mut result, one_byte_result);
            Self::CopyStringCharacters_String_(
                this,
                TypedCodeAssemblerVariable_String_::value(&raw const var_left),
                TypedCodeAssemblerVariable_String_::value(&raw const result),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                word_left_length,
                String_::ONE_BYTE_ENCODING,
                String_::ONE_BYTE_ENCODING,
            );
            Self::CopyStringCharacters_String_(
                this,
                TypedCodeAssemblerVariable_String_::value(&raw const var_right),
                TypedCodeAssemblerVariable_String_::value(&raw const result),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                word_left_length,
                word_right_length,
                String_::ONE_BYTE_ENCODING,
                String_::ONE_BYTE_ENCODING,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut two_byte);
            {
                // Two-byte sequential string case
                let two_byte_result = TNode_String_::new_SeqTwoByteString(
                    TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        new_length,
                    ),
                );
                StringBuiltinsAssembler_StringAdd_Lambda::call(&raw const bail_if_not_sequential);
                TypedCodeAssemblerVariable_String_::op_assign(&raw mut result, two_byte_result);
                let mut left_two_byte = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut left_two_byte,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _left_two_byte = rt::guard(&raw mut left_two_byte);
                let mut right_two_byte = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut right_two_byte,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _right_two_byte = rt::guard(&raw mut right_two_byte);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNotSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(left_instance_type),
                        kStringEncodingMask,
                    )),
                    &raw mut left_two_byte,
                    goto_hint::kNone,
                );
                // Left is one-byte (right must be two-byte).
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable_String_::value(&raw const var_left),
                    TypedCodeAssemblerVariable_String_::value(&raw const result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    String_::ONE_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut right_two_byte);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut left_two_byte);
                // Left is two-byte, right is unknown.
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable_String_::value(&raw const var_left),
                    TypedCodeAssemblerVariable_String_::value(&raw const result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    String_::TWO_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNotSetWord32(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(right_instance_type),
                        kStringEncodingMask,
                    )),
                    &raw mut right_two_byte,
                    goto_hint::kNone,
                );
                // Left was two-byte, right is one-byte.
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable_String_::value(&raw const var_right),
                    TypedCodeAssemblerVariable_String_::value(&raw const result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    word_right_length,
                    String_::ONE_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut right_two_byte);
                Self::CopyStringCharacters_String_(
                    this,
                    TypedCodeAssemblerVariable_String_::value(&raw const var_right),
                    TypedCodeAssemblerVariable_String_::value(&raw const result),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    word_left_length,
                    word_right_length,
                    String_::TWO_BYTE_ENCODING,
                    String_::TWO_BYTE_ENCODING,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow);
            // Try to unwrap indirect strings, restart the above attempt on success.
            Self::MaybeDerefIndirectStrings(
                this,
                &raw mut var_left,
                left_instance_type,
                &raw mut var_right,
                right_instance_type,
                &raw mut non_cons,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut runtime);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_44f1(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringAdd,
                    TNode_Object::new_Union_Smi_Context(context),
                    left,
                    right,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_String_::value(&raw const result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringAdd_Lambda {
    pub this_: *mut StringBuiltinsAssembler,
    pub var_left: *mut TypedCodeAssemblerVariable_String_,
    pub runtime: *mut CodeAssemblerLabel,
    pub var_right: *mut TypedCodeAssemblerVariable_String_,
}

impl StringBuiltinsAssembler_StringAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSequentialString(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(TypedCodeAssemblerVariable_String_::value((*this).var_left)),
            )),
            (*this).runtime,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSequentialString(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(TypedCodeAssemblerVariable_String_::value((*this).var_right)),
            )),
            (*this).runtime,
            goto_hint::kNone,
        );
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn BranchIfCanDerefIndirectString(
        this: *mut Self,
        string: TNode_String_,
        instance_type: TNode_Int32T,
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
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(representation),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kThinStringTag as i32,
                )),
            )),
            can_deref,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(representation),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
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
            TNode_HeapObject::new_String_(string),
            offset_of!(ConsString, second_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyString(
                this as *mut CodeStubAssembler,
                TNode_Object::new_String_(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_434c9.p() }),
            )),
            can_deref,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, cannot_deref);
    }

    pub unsafe fn DerefIndirectString(
        this: *mut Self,
        var_string: *mut TypedCodeAssemblerVariable_String_,
        instance_type: TNode_Int32T,
    ) {
        TypedCodeAssemblerVariable_String_::op_assign(
            var_string,
            CodeStubAssembler::LoadObjectField_String_(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(TypedCodeAssemblerVariable_String_::value(var_string)),
                offset_of!(ThinString, actual_) as i32,
            ),
        );
    }

    pub unsafe fn MaybeDerefIndirectString(
        this: *mut Self,
        var_string: *mut TypedCodeAssemblerVariable_String_,
        instance_type: TNode_Int32T,
        did_deref: *mut CodeAssemblerLabel,
        cannot_deref: *mut CodeAssemblerLabel,
    ) {
        let mut deref = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut deref,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _deref = rt::guard(&raw mut deref);
        Self::BranchIfCanDerefIndirectString(
            this,
            TypedCodeAssemblerVariable_String_::value(var_string),
            instance_type,
            &raw mut deref,
            cannot_deref,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut deref);
        Self::DerefIndirectString(this, var_string, instance_type);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, did_deref);
    }

    pub unsafe fn MaybeDerefIndirectStrings(
        this: *mut Self,
        var_left: *mut TypedCodeAssemblerVariable_String_,
        left_instance_type: TNode_Int32T,
        var_right: *mut TypedCodeAssemblerVariable_String_,
        right_instance_type: TNode_Int32T,
        did_something: *mut CodeAssemblerLabel,
    ) {
        let mut did_nothing_left = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut did_nothing_left,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _did_nothing_left = rt::guard(&raw mut did_nothing_left);
        let mut did_something_left = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut did_something_left,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _did_something_left = rt::guard(&raw mut did_something_left);
        let mut didnt_do_anything = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut didnt_do_anything,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _didnt_do_anything = rt::guard(&raw mut didnt_do_anything);
        Self::MaybeDerefIndirectString(
            this,
            var_left,
            left_instance_type,
            &raw mut did_something_left,
            &raw mut did_nothing_left,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut did_something_left);
        Self::MaybeDerefIndirectString(this, var_right, right_instance_type, did_something, did_something);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut did_nothing_left);
        Self::MaybeDerefIndirectString(this, var_right, right_instance_type, did_something, &raw mut didnt_do_anything);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut didnt_do_anything);
    }

    pub unsafe fn DerefIndirectString_TNode_String_(
        this: *mut Self,
        string: TNode_String_,
        instance_type: TNode_Int32T,
        cannot_deref: *mut CodeAssemblerLabel,
    ) -> TNode_String_ {
        let mut deref = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut deref,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _deref = rt::guard(&raw mut deref);
        Self::BranchIfCanDerefIndirectString(this, string, instance_type, &raw mut deref, cannot_deref);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut deref);
        CodeStubAssembler::LoadObjectField_String_(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_String_(string),
            offset_of!(ThinString, actual_) as i32,
        )
    }
}

impl Generate {
    pub unsafe fn StringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringAdd_NoMapCheckAssembler);
        StringAdd_NoMapCheckAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringAdd_NoMapCheck".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            711,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringAdd_NoMapCheck);
        StringAdd_NoMapCheckAssembler::GenerateStringAdd_NoMapCheckImpl(&raw mut assembler);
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
            TNode_Object::new_String_(StringBuiltinsAssembler::StringAdd(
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
    ) -> TNode_String_ {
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
        CodeAssembler::UncheckedParameter_Union_Smi_Context(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn SubString(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SubStringAssembler);
        SubStringAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SubString".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            720,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::SubString);
        SubStringAssembler::GenerateSubStringImpl(&raw mut assembler);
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
            TNode_Object::new_String_(StringBuiltinsAssembler::SubString(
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
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: SubStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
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
        lhs: TNode_String_,
        rhs: TNode_String_,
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
        let mut end = TNode_IntPtrT::new();
        let mut var_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_offset,
            begin,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_offset = rt::guard(&raw mut var_offset);
        let mut chunk_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut chunk_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _chunk_loop = rt::guard(&raw mut chunk_loop);
        let mut char_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut char_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _char_loop = rt::guard(&raw mut char_loop);
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(&raw mut if_done);
        let char_size: i32 = 1;
        end = CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, begin, length);
        // Unrolled first iteration.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut if_done,
            goto_hint::kNone,
        );
        let kChunkSize: i32 = kTaggedSize;
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(lhs_chunk),
                    TNode_Word32T::new_Uint32T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word64T::new_Uint64T(lhs_chunk),
                    TNode_Word64T::new_Uint64T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_offset,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                SeqOneByteString::OffsetOfDataStart_SeqOneByteString()
                    .wrapping_sub(kHeapObjectTag)
                    .wrapping_add(kChunkSize) as isize,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut chunk_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut chunk_loop);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
                TNode_WordT::new_IntPtrT(end),
            )),
            &raw mut if_done,
            goto_hint::kNone,
        );
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(lhs_chunk),
                    TNode_Word32T::new_Uint32T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word64T::new_Uint64T(lhs_chunk),
                    TNode_Word64T::new_Uint64T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kChunkSize as isize),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut chunk_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut char_loop);
        {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
                    TNode_WordT::new_IntPtrT(end),
                )),
                &raw mut if_done,
                goto_hint::kNone,
            );
            let lhs_char = CodeAssembler::Load_Uint8T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let rhs_char = CodeAssembler::Load_Uint8T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let mut if_charsdiffer = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_charsdiffer,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_charsdiffer = rt::guard(&raw mut if_charsdiffer);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint8T(lhs_char),
                    TNode_Word32T::new_Uint8T(rhs_char),
                )),
                &raw mut if_charsdiffer,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_offset,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, char_size as isize),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut char_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_charsdiffer);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint8T(lhs_char),
                    TNode_Word32T::new_Uint8T(rhs_char),
                )),
                if_less,
                if_greater,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(lhs_length),
                TNode_WordT::new_IntPtrT(rhs_length),
            )),
            if_equal,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(lhs_length),
                TNode_WordT::new_IntPtrT(rhs_length),
            )),
            if_less,
            if_greater,
            branch_hint::kNone,
        );
    }

    pub unsafe fn GenerateSeqStringRelationalComparison_SeqTwoByteString_Uint16T(
        this: *mut Self,
        lhs: TNode_String_,
        rhs: TNode_String_,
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
        let mut end = TNode_IntPtrT::new();
        let mut var_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_offset,
            begin,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_offset = rt::guard(&raw mut var_offset);
        let mut chunk_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut chunk_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _chunk_loop = rt::guard(&raw mut chunk_loop);
        let mut char_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut char_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_offset as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _char_loop = rt::guard(&raw mut char_loop);
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(&raw mut if_done);
        let char_size: i32 = 2;
        end = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            begin,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, length, length),
        );
        // Unrolled first iteration.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut if_done,
            goto_hint::kNone,
        );
        let kChunkSize: i32 = kTaggedSize;
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(lhs_chunk),
                    TNode_Word32T::new_Uint32T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBeginOffset as isize,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word64T::new_Uint64T(lhs_chunk),
                    TNode_Word64T::new_Uint64T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_offset,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString()
                    .wrapping_sub(kHeapObjectTag)
                    .wrapping_add(kChunkSize) as isize,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut chunk_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut chunk_loop);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
                TNode_WordT::new_IntPtrT(end),
            )),
            &raw mut if_done,
            goto_hint::kNone,
        );
        if kChunkSize == ElementSizeInBytes(machine_representation::kWord32) {
            let lhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(lhs_chunk),
                    TNode_Word32T::new_Uint32T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        } else {
            let lhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let rhs_chunk = CodeAssembler::Load_Uint64T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word64NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word64T::new_Uint64T(lhs_chunk),
                    TNode_Word64T::new_Uint64T(rhs_chunk),
                )),
                &raw mut char_loop,
                goto_hint::kNone,
            );
        }
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kChunkSize as isize),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut chunk_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut char_loop);
        {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
                    TNode_WordT::new_IntPtrT(end),
                )),
                &raw mut if_done,
                goto_hint::kNone,
            );
            let lhs_char = CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                lhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let rhs_char = CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                rhs.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset)),
            );
            let mut if_charsdiffer = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_charsdiffer,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_charsdiffer = rt::guard(&raw mut if_charsdiffer);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint16T(lhs_char),
                    TNode_Word32T::new_Uint16T(rhs_char),
                )),
                &raw mut if_charsdiffer,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_offset,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_offset),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, char_size as isize),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut char_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_charsdiffer);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint16T(lhs_char),
                    TNode_Word32T::new_Uint16T(rhs_char),
                )),
                if_less,
                if_greater,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(lhs_length),
                TNode_WordT::new_IntPtrT(rhs_length),
            )),
            if_equal,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(lhs_length),
                TNode_WordT::new_IntPtrT(rhs_length),
            )),
            if_less,
            if_greater,
            branch_hint::kNone,
        );
    }

    pub unsafe fn GenerateStringRelationalComparison(
        this: *mut Self,
        left: TNode_String_,
        right: TNode_String_,
        op: StringBuiltinsAssembler_StringComparison,
    ) {
        let mut var_left = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_left,
            left,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_left = rt::guard(&raw mut var_left);
        let mut var_right = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_right,
            right,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_right = rt::guard(&raw mut var_right);
        let mut if_less = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_less,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_less = rt::guard(&raw mut if_less);
        let mut if_equal = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_equal,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_equal = rt::guard(&raw mut if_equal);
        let mut if_greater = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_greater,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_greater = rt::guard(&raw mut if_greater);
        let mut restart = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut restart,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_left as *mut CodeAssemblerVariable,
                    &raw mut var_right as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _restart = rt::guard(&raw mut restart);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut restart);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut restart);
        let lhs = TypedCodeAssemblerVariable_String_::value(&raw const var_left);
        let rhs = TypedCodeAssemblerVariable_String_::value(&raw const var_right);
        // Fast check to see if {lhs} and {rhs} refer to the same String object.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_String_(lhs),
                TNode_0ae0::new_String_(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_16473.p() }),
            )),
            &raw mut if_equal,
            goto_hint::kNone,
        );
        // Load instance types of {lhs} and {rhs}.
        let lhs_instance_type =
            CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, TNode_HeapObject::new_String_(lhs));
        let rhs_instance_type =
            CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, TNode_HeapObject::new_String_(rhs));
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Int32T::new_Uint16T(lhs_instance_type),
            CodeAssembler::Word32Shl_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Int32T::new_Uint16T(rhs_instance_type),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 8),
            ),
        );
        // Check that both {lhs} and {rhs} are flat one-byte strings.
        let kBothStringRepresentationAndEncodingMask =
            (kStringRepresentationAndEncodingMask | (kStringRepresentationAndEncodingMask << 8)) as i32;
        let kBothSeqOneByteStringTag = (kSeqOneByteStringTag | (kSeqOneByteStringTag << 8)) as i32;
        let kBothSeqTwoByteStringTag = (kSeqTwoByteStringTag | (kSeqTwoByteStringTag << 8)) as i32;
        let mut if_bothonebyteseqstrings = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bothonebyteseqstrings,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bothonebyteseqstrings = rt::guard(&raw mut if_bothonebyteseqstrings);
        let mut if_bothtwobytesseqstrings = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bothtwobytesseqstrings,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bothtwobytesseqstrings = rt::guard(&raw mut if_bothtwobytesseqstrings);
        let mut if_notbothseqstrings = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notbothseqstrings,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notbothseqstrings = rt::guard(&raw mut if_notbothseqstrings);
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
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(both_string_tags),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothSeqOneByteStringTag,
                )),
            )),
            &raw mut if_bothonebyteseqstrings,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(both_string_tags),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kBothSeqTwoByteStringTag,
                )),
            )),
            &raw mut if_bothtwobytesseqstrings,
            &raw mut if_notbothseqstrings,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_bothonebyteseqstrings);
        Self::GenerateSeqStringRelationalComparison_SeqOneByteString_Uint8T(
            this,
            lhs,
            rhs,
            &raw mut if_less,
            &raw mut if_equal,
            &raw mut if_greater,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_bothtwobytesseqstrings);
        Self::GenerateSeqStringRelationalComparison_SeqTwoByteString_Uint16T(
            this,
            lhs,
            rhs,
            &raw mut if_less,
            &raw mut if_equal,
            &raw mut if_greater,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notbothseqstrings);
        // Try to unwrap indirect strings, restart the above attempt on success.
        Self::MaybeDerefIndirectStrings(
            this,
            &raw mut var_left,
            TNode_Int32T::new_Uint16T(lhs_instance_type),
            &raw mut var_right,
            TNode_Int32T::new_Uint16T(rhs_instance_type),
            &raw mut restart,
        );
        match op {
            string_builtins_assembler_string_comparison::kLessThan => {
                CodeAssembler::TailCallRuntime_TNode_String__TNode_String_(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringLessThan,
                    TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kLessThanOrEqual => {
                CodeAssembler::TailCallRuntime_TNode_String__TNode_String_(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringLessThanOrEqual,
                    TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThan => {
                CodeAssembler::TailCallRuntime_TNode_String__TNode_String_(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringGreaterThan,
                    TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::TailCallRuntime_TNode_String__TNode_String_(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringGreaterThanOrEqual,
                    TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::TailCallRuntime_TNode_String__TNode_String_(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringCompare,
                    TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    lhs,
                    rhs,
                );
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_less);
        match op {
            string_builtins_assembler_string_comparison::kLessThan
            | string_builtins_assembler_string_comparison::kLessThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThan
            | string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, -1)),
                );
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_equal);
        match op {
            string_builtins_assembler_string_comparison::kLessThan
            | string_builtins_assembler_string_comparison::kGreaterThan => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
                );
            }
            string_builtins_assembler_string_comparison::kLessThanOrEqual
            | string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
                );
            }
            _ => {}
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_greater);
        match op {
            string_builtins_assembler_string_comparison::kLessThan
            | string_builtins_assembler_string_comparison::kLessThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
                );
            }
            string_builtins_assembler_string_comparison::kGreaterThan
            | string_builtins_assembler_string_comparison::kGreaterThanOrEqual => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                );
            }
            string_builtins_assembler_string_comparison::kCompare => {
                CodeAssembler::Return_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1)),
                );
            }
            _ => {}
        }
    }
}

impl Generate {
    pub unsafe fn StringEqual(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringEqualAssembler);
        StringEqualAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            961,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringEqual);
        StringEqualAssembler::GenerateStringEqualImpl(&raw mut assembler);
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
        StringBuiltinsAssembler::GenerateStringEqual(this as *mut StringBuiltinsAssembler, left, right, length);
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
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
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringLessThan(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringLessThanAssembler);
        StringLessThanAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringLessThan".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            971,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringLessThan);
        StringLessThanAssembler::GenerateStringLessThanImpl(&raw mut assembler);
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
    ) -> TNode_String_ {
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
        let mut assembler = rt::room!(StringLessThanOrEqualAssembler);
        StringLessThanOrEqualAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringLessThanOrEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            977,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringLessThanOrEqual);
        StringLessThanOrEqualAssembler::GenerateStringLessThanOrEqualImpl(&raw mut assembler);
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
    ) -> TNode_String_ {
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
        let mut assembler = rt::room!(StringGreaterThanAssembler);
        StringGreaterThanAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringGreaterThan".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            984,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringGreaterThan);
        StringGreaterThanAssembler::GenerateStringGreaterThanImpl(&raw mut assembler);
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
    ) -> TNode_String_ {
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
        let mut assembler = rt::room!(StringCompareAssembler);
        StringCompareAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringCompare".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            991,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringCompare);
        StringCompareAssembler::GenerateStringCompareImpl(&raw mut assembler);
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
    ) -> TNode_String_ {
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
        let mut assembler = rt::room!(StringGreaterThanOrEqualAssembler);
        StringGreaterThanOrEqualAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringGreaterThanOrEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            997,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringGreaterThanOrEqual);
        StringGreaterThanOrEqualAssembler::GenerateStringGreaterThanOrEqualImpl(&raw mut assembler);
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
    ) -> TNode_String_ {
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
    pub unsafe fn WasmJSStringEqual(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmJSStringEqualAssembler);
        WasmJSStringEqualAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmJSStringEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1010,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmJSStringEqual);
        WasmJSStringEqualAssembler::GenerateWasmJSStringEqualImpl(&raw mut assembler);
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
        StringBuiltinsAssembler::GenerateStringEqual(this as *mut StringBuiltinsAssembler, left, right, length);
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: StringEqualDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmStringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmStringAdd_NoMapCheckAssembler);
        WasmStringAdd_NoMapCheckAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmStringAdd_NoMapCheck".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1026,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmStringAdd_NoMapCheck);
        WasmStringAdd_NoMapCheckAssembler::GenerateWasmStringAdd_NoMapCheckImpl(&raw mut assembler);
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
            TNode_Object::new_String_(StringBuiltinsAssembler::StringAdd(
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
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Union_Smi_Context(
        this: *mut Self,
        index: WasmStringAdd_NoMapCheckDescriptor_ParameterIndices,
    ) -> TNode_Union_Smi_Context {
        CodeAssembler::UncheckedParameter_Union_Smi_Context(&raw mut (*this).base.base.base_CodeAssembler, index)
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
        let mut assembler = rt::room!(WasmStringCompareAssembler);
        WasmStringCompareAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmStringCompare".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1035,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmStringCompare);
        WasmStringCompareAssembler::GenerateWasmStringCompareImpl(&raw mut assembler);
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
    ) -> TNode_String_ {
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
    pub unsafe fn StringFromCodePointAt(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringFromCodePointAtAssembler);
        StringFromCodePointAtAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringFromCodePointAt".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1052,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringFromCodePointAt);
        StringFromCodePointAtAssembler::GenerateStringFromCodePointAtImpl(&raw mut assembler);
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
            TNode_Object::new_String_(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringAtAsStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: StringAtAsStringDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StringFromCharCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringFromCharCodeAssembler);
        StringFromCharCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringFromCharCode".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1072,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringFromCharCode);
        StringFromCharCodeAssembler::GenerateStringFromCharCodeImpl(&raw mut assembler);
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
        let mut arguments = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut arguments, &raw mut (*this).base.base, argc);
        let unsigned_argc = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                &raw mut (*this).base.base,
                CodeStubArguments::GetLengthWithoutReceiver(&raw const arguments),
            )),
        );
        // Check if we have exactly one argument (plus the implicit receiver), i.e.
        // if the parent frame is not an inlined arguments frame.
        let mut if_oneargument = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_oneargument,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_oneargument = rt::guard(&raw mut if_oneargument);
        let mut if_notoneargument = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notoneargument,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notoneargument = rt::guard(&raw mut if_notoneargument);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubArguments::GetLengthWithoutReceiver(&raw const arguments)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    1,
                )),
            )),
            &raw mut if_oneargument,
            &raw mut if_notoneargument,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_oneargument);
        // Single argument case, perform fast single character string cache lookup
        // for one-byte code units, or fall back to creating a single character
        // string on the fly otherwise.
        let code = TNode_Object::new_JSAny(CodeStubArguments::AtIndex(&raw const arguments, 0));
        let code32 = CodeStubAssembler::TruncateTaggedToWord32(&raw mut (*this).base.base, context, code);
        let mut code16 = CodeStubAssembler::TruncateWord32ToUint16(&raw mut (*this).base.base, code32);
        let result = CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(&raw mut (*this).base.base, code16);
        CodeStubArguments::PopAndReturn(&raw mut arguments, TNode_JSAny::new_String_(result));
        let mut code16 = TNode_Word32T::new();
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_notoneargument);
        {
            let mut two_byte = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut two_byte,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _two_byte = rt::guard(&raw mut two_byte);
            // Assume that the resulting string contains only one-byte characters.
            let mut one_byte_result = TNode_String_::new_Union_SeqOneByteString_String_(
                TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    unsigned_argc,
                ),
            );
            let mut var_max_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_max_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_max_index = rt::guard(&raw mut var_max_index);
            // Iterate over the incoming arguments, converting them to 8-bit character
            // codes. Stop if any of the conversions generates a code that doesn't fit
            // in 8 bits.
            let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[&raw mut var_max_index as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base.base_CodeAssembler),
            );
            {
                rt::large_temp!(t_1, __Cr_function_fn_12ddf);
                __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_ffc30(
                    t_1.p(),
                    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113 {
                        this_: this,
                        context: &raw mut context,
                        code16: &raw mut code16,
                        two_byte: &raw mut two_byte,
                        var_max_index: &raw mut var_max_index,
                        one_byte_result: &raw mut one_byte_result,
                    },
                );
                CodeStubArguments::ForEach_ZoneVector_CodeAssemblerVariable_ptr_ref(
                    &raw const arguments,
                    &raw const vars,
                    t_1.live(),
                    TNode_IntPtrT::new(),
                    TNode_IntPtrT::new(),
                );
            }
            CodeStubArguments::PopAndReturn(&raw mut arguments, TNode_JSAny::new_String_(one_byte_result));
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut two_byte);
            // At least one of the characters in the string requires a 16-bit
            // representation.  Allocate a SeqTwoByteString to hold the resulting
            // string.
            let mut two_byte_result = TNode_String_::new_Union_SeqTwoByteString_String_(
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
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_max_index),
                String_::ONE_BYTE_ENCODING,
                String_::TWO_BYTE_ENCODING,
            );
            // Write the character that caused the 8-bit to 16-bit fault.
            let max_index_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_max_index),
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
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_max_index,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_max_index),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
                ),
            );
            // Resume copying the passed-in arguments from the same place where the
            // 8-bit copy stopped, but this time copying over all of the characters
            // using a 16-bit representation.
            {
                rt::large_temp!(t_2, __Cr_function_fn_12ddf);
                __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_ff350(
                    t_2.p(),
                    StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159 {
                        this_: this,
                        context: &raw mut context,
                        var_max_index: &raw mut var_max_index,
                        two_byte_result: &raw mut two_byte_result,
                    },
                );
                CodeStubArguments::ForEach_ZoneVector_CodeAssemblerVariable_ptr_ref(
                    &raw const arguments,
                    &raw const vars,
                    t_2.live(),
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_max_index),
                    TNode_IntPtrT::new(),
                );
            }
            CodeStubArguments::PopAndReturn(&raw mut arguments, TNode_JSAny::new_String_(two_byte_result));
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113 {
    pub this_: *mut StringFromCharCodeAssembler,
    pub context: *mut TNode_Context,
    pub code16: *mut TNode_Word32T,
    pub two_byte: *mut CodeAssemblerLabel,
    pub var_max_index: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub one_byte_result: *mut TNode_String_,
}

impl StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1113 {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode_Object) {
        let code32 =
            CodeStubAssembler::TruncateTaggedToWord32(&raw mut (*(*this).this_).base.base, *(*this).context, arg);
        *(*this).code16 = TNode_Word32T::new_Uint16T(CodeStubAssembler::TruncateWord32ToUint16(
            &raw mut (*(*this).this_).base.base,
            code32,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                *(*this).code16,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    String_::kMaxOneByteCharCode,
                )),
            )),
            (*this).two_byte,
            goto_hint::kNone,
        );
        // The {code16} fits into the SeqOneByteString {one_byte_result}.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            &raw mut (*(*this).this_).base.base,
            TypedCodeAssemblerVariable_IntPtrT::value((*this).var_max_index),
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
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            (*this).var_max_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value((*this).var_max_index),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159 {
    pub this_: *mut StringFromCharCodeAssembler,
    pub context: *mut TNode_Context,
    pub var_max_index: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub two_byte_result: *mut TNode_String_,
}

impl StringFromCharCodeAssembler_GenerateStringFromCharCodeImpl_Lambda_1159 {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode_Object) {
        let code32 =
            CodeStubAssembler::TruncateTaggedToWord32(&raw mut (*(*this).this_).base.base, *(*this).context, arg);
        let code16 = CodeStubAssembler::TruncateWord32ToUint16(&raw mut (*(*this).this_).base.base, code32);
        let offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            &raw mut (*(*this).this_).base.base,
            TypedCodeAssemblerVariable_IntPtrT::value((*this).var_max_index),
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
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            (*this).var_max_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable_IntPtrT::value((*this).var_max_index),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
            ),
        );
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn MaybeCallFunctionAtSymbol(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_JSAny,
        maybe_string: TNode_Object,
        symbol: Handle_Symbol,
        additional_property_to_check: PrototypeCheckAssembler_DescriptorIndexNameValue,
        regexp_call: *const __Cr_function_fn_d0930,
        generic_call: *const __Cr_function_fn_b4b16,
    ) {
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(object),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiver(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        // Take the fast path for RegExps.
        // There's two conditions: {object} needs to be a fast regexp, and
        // {maybe_string} must be a string (we can't call ToString on the fast path
        // since it may mutate {object}).
        {
            let mut stub_call = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut stub_call,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _stub_call = rt::guard(&raw mut stub_call);
            let mut slow_lookup = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut slow_lookup,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _slow_lookup = rt::guard(&raw mut slow_lookup);
            let heap_object = CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_JSAny(&raw mut (*this).base.base_CodeAssembler, object, rt::EMPTY.as_ptr()),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(maybe_string),
                )),
                &raw mut slow_lookup,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            maybe_string,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut slow_lookup,
                goto_hint::kNone,
            );
            // Note we don't run a full (= permissive) check here, because passing the
            // check implies calling the fast variants of target builtins, which assume
            // we've already made their appropriate fast path checks. This is not the
            // case though; e.g.: some of the target builtins access flag getters.
            // TODO(jgruber): Handle slow flag accesses on the fast path and make this
            // permissive.
            let mut regexp_asm = rt::room!(RegExpBuiltinsAssembler);
            RegExpBuiltinsAssembler::ctor(
                &raw mut regexp_asm,
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            );
            let _regexp_asm = rt::guard(&raw mut regexp_asm);
            RegExpBuiltinsAssembler::BranchIfFastRegExp(
                &raw mut regexp_asm,
                context,
                heap_object,
                CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, heap_object),
                base_Flags_Flag_u32_4ebe6::new_Flag(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
                optional_DescriptorIndexNameValue::new_DescriptorIndexNameValue_ref_0(additional_property_to_check),
                &raw mut stub_call,
                &raw mut slow_lookup,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut stub_call);
            // TODO(jgruber): Add a no-JS scope once it exists.
            __Cr_function_fn_d0930::call(regexp_call);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow_lookup);
        }
        // Fall back to a slow lookup of {heap_object[symbol]}.
        //
        // The spec uses GetMethod({heap_object}, {symbol}), which has a few quirks:
        // * null values are turned into undefined, and
        // * an exception is thrown if the value is not undefined, null, or callable.
        // We handle the former by jumping to {out} for null values as well, while
        // the latter is already handled by the Call({maybe_func}) operation.
        let maybe_func = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            object,
            Handle_Name::new_Symbol(symbol),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                maybe_func,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f0f5.p() }),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                maybe_func,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27661.p() }),
            )),
            &raw mut out,
            goto_hint::kNone,
        );
        // Attempt to call the function.
        __Cr_function_fn_b4b16::call(generic_call, maybe_func);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
    }

    pub unsafe fn IndexOfDollarChar(this: *mut Self, context: TNode_Context, string: TNode_String_) -> TNode_Smi {
        let dollar_string =
            TNode_String_::new_InternalizedString(CodeAssembler::HeapConstantNoHole_InternalizedString(
                &raw mut (*this).base.base_CodeAssembler,
                FactoryBase_Factory::dollar_string(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_CodeAssembler,
                )) as *mut FactoryBase_Factory),
            ));
        let dollar_ix = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_c04c(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::StringIndexOf,
                TNode_Object::new_Context(context),
                string,
                dollar_string,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            ),
            rt::EMPTY.as_ptr(),
        ));
        dollar_ix
    }

    pub unsafe fn GetSubstitution(
        this: *mut Self,
        context: TNode_Context,
        subject_string: TNode_String_,
        match_start_index: TNode_Smi,
        match_end_index: TNode_Smi,
        replace_string: TNode_String_,
    ) -> TNode_String_ {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_result,
            replace_string,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
        let dollar_index = Self::IndexOfDollarChar(this, context, replace_string);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(Self::SmiIsNegative(this, dollar_index)),
            &raw mut out,
            &raw mut runtime,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        let matched = CodeAssembler::CallBuiltin_Object_f136(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StringSubstring,
            TNode_Object::new_Context(context),
            subject_string,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, match_start_index),
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, match_end_index),
        );
        let replacement_string =
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_c7cd(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kGetSubstitution,
                    TNode_Object::new_Context(context),
                    matched,
                    subject_string,
                    match_start_index,
                    replace_string,
                    dollar_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, replacement_string);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut out);
        TypedCodeAssemblerVariable_String_::value(&raw const var_result)
    }
}

impl Generate {
    pub unsafe fn StringPrototypeReplace(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringPrototypeReplaceAssembler);
        StringPrototypeReplaceAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeReplace".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1287,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringPrototypeReplace);
        StringPrototypeReplaceAssembler::GenerateStringPrototypeReplaceImpl(&raw mut assembler);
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
        let mut out = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut out,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(&raw mut out);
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
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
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
                rt::large_temp!(t_1, __Cr_function_fn_d0930);
                rt::large_temp!(t_2, __Cr_function_fn_b4b16);
                StringBuiltinsAssembler::MaybeCallFunctionAtSymbol(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    search,
                    TNode_Object::new_JSAny(receiver),
                    FactoryBase_Factory::replace_symbol(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    )) as *mut FactoryBase_Factory),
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
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let subject_string =
            CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(receiver));
        let search_string =
            CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(search));
        let subject_length = CodeStubAssembler::LoadStringLengthAsWord(&raw mut (*this).base.base, subject_string);
        let search_length = CodeStubAssembler::LoadStringLengthAsWord(&raw mut (*this).base.base, search_string);
        // Fast-path single-char {search}, long cons {receiver}, and simple string
        // {replace}.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(&raw mut next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(search_length),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        1,
                    )),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThan(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(subject_length),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_JSAny(replace),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        replace,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            let replace_string =
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_String__String_(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    replace,
                    rt::EMPTY.as_ptr(),
                ));
            let subject_instance_type = CodeStubAssembler::LoadInstanceType(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_String_(subject_string),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsConsStringInstanceType(
                    &raw mut (*this).base.base,
                    TNode_Int32T::new_Uint16T(subject_instance_type),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsPositiveSmi(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Smi(StringBuiltinsAssembler::IndexOfDollarChar(
                        this as *mut StringBuiltinsAssembler,
                        context,
                        replace_string,
                    )),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            // Searching by traversing a cons string tree and replace with cons of
            // slices works only when the replaced string is a single character, being
            // replaced by a simple string and only pays off for long strings.
            // TODO(jgruber): Reevaluate if this is still beneficial.
            // TODO(jgruber): TailCallRuntime when it correctly handles adapter frames.
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_b4ac(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kStringReplaceOneCharWithString,
                    TNode_Object::new_Context(context),
                    subject_string,
                    search_string,
                    replace_string,
                ),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let match_start_index = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_c04c(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::StringIndexOf,
                TNode_Object::new_Context(context),
                subject_string,
                search_string,
                smi_zero,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Early exit if no match found.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_3 = rt::guard(&raw mut next);
            let mut return_subject = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut return_subject,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_subject = rt::guard(&raw mut return_subject);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(StringBuiltinsAssembler::SmiIsNegative(
                    this as *mut StringBuiltinsAssembler,
                    match_start_index,
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            // The spec requires to perform ToString(replace) if the {replace} is not
            // callable even if we are going to exit here.
            // Since ToString() being applied to Smi does not have side effects for
            // numbers we can skip it.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_JSAny(replace),
                )),
                &raw mut return_subject,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallableMap(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::LoadMap(
                        &raw mut (*this).base.base,
                        CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_JSAny(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                replace,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                )),
                &raw mut return_subject,
                goto_hint::kNone,
            );
            // TODO(jgruber): Could introduce ToStringSideeffectsStub which only
            // performs observable parts of ToString.
            CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(replace));
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut return_subject);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_subject);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Object::new_String_(subject_string),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let match_end_index = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base,
            match_start_index,
            CodeStubAssembler::SmiFromIntPtr(&raw mut (*this).base.base, search_length),
        );
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor_TNode_String_(
            &raw mut var_result,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::EmptyStringConstant(
                &raw mut (*this).base.base,
            )),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_result = rt::guard(&raw mut var_result);
        // Compute the prefix.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_4 = rt::guard(&raw mut next);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    match_start_index,
                    smi_zero,
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            let prefix = CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_f136(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringSubstring,
                    TNode_Object::new_Context(context),
                    subject_string,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                    CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, match_start_index),
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, prefix);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let mut if_iscallablereplace = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_iscallablereplace,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_iscallablereplace = rt::guard(&raw mut if_iscallablereplace);
        let mut if_notcallablereplace = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notcallablereplace,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notcallablereplace = rt::guard(&raw mut if_notcallablereplace);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_JSAny(replace),
            )),
            &raw mut if_notcallablereplace,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallableMap(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadMap(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        replace,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            )),
            &raw mut if_iscallablereplace,
            &raw mut if_notcallablereplace,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_iscallablereplace);
        let replacement = TNode_Object::new_JSAny(CodeStubAssembler::Call_JSAny_6f24(
            &raw mut (*this).base.base,
            context,
            replace,
            TNode_JSAny::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            search_string,
            match_start_index,
            subject_string,
        ));
        let replacement_string = CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, replacement);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_b753(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringAdd_NoMapCheck,
                    TNode_Object::new_Context(context),
                    TypedCodeAssemblerVariable_String_::value(&raw const var_result),
                    replacement_string,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_notcallablereplace);
        let replace_string =
            CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(replace));
        let replacement = TNode_Object::new_String_(StringBuiltinsAssembler::GetSubstitution(
            this as *mut StringBuiltinsAssembler,
            context,
            subject_string,
            match_start_index,
            match_end_index,
            replace_string,
        ));
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_6eaa(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringAdd_NoMapCheck,
                    TNode_Object::new_Context(context),
                    TypedCodeAssemblerVariable_String_::value(&raw const var_result),
                    replacement,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut out);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut out);
        let suffix = CodeAssembler::CallBuiltin_Object_f136(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::StringSubstring,
            TNode_Object::new_Context(context),
            subject_string,
            CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, match_end_index),
            subject_length,
        );
        let result = CodeAssembler::CallBuiltin_Object_6eaa(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::StringAdd_NoMapCheck,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_String_::value(&raw const var_result),
            suffix,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304 {
    pub this_: *mut StringPrototypeReplaceAssembler,
    pub context: TNode_Context,
    pub search: TNode_JSAny,
    pub receiver: TNode_JSAny,
    pub replace: TNode_JSAny,
}

impl StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1304 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_1d58(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                builtin::RegExpReplace,
                TNode_Object::new_Context((*this).context),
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
    pub context: TNode_Context,
    pub search: TNode_JSAny,
    pub receiver: TNode_JSAny,
    pub replace: TNode_JSAny,
}

impl StringPrototypeReplaceAssembler_GenerateStringPrototypeReplaceImpl_Lambda_1308 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode_Object) {
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode_Object::new_JSAny(CodeStubAssembler::Call_Object_TNode_JSAny_TNode_JSAny(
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
    pub unsafe fn StringPrototypeMatchAll(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringPrototypeMatchAllAssembler);
        StringPrototypeMatchAllAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeMatchAll".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1452,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringPrototypeMatchAll);
        StringPrototypeMatchAllAssembler::GenerateStringPrototypeMatchAllImpl(&raw mut assembler);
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
        let mut regexp_asm = rt::room!(RegExpMatchAllAssembler);
        RegExpMatchAllAssembler::ctor(
            &raw mut regexp_asm,
            CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler),
        );
        let _regexp_asm = rt::guard(&raw mut regexp_asm);
        {
            let mut fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut fast,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _fast = rt::guard(&raw mut fast);
            let mut slow = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut slow,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _slow = rt::guard(&raw mut slow);
            let mut throw_exception = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut throw_exception,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_exception = rt::guard(&raw mut throw_exception);
            let mut throw_flags_exception = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut throw_flags_exception,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_flags_exception = rt::guard(&raw mut throw_flags_exception);
            let mut maybe_call_matcher = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut maybe_call_matcher,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _maybe_call_matcher = rt::guard(&raw mut maybe_call_matcher);
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            // 2. If regexp is an Object, then
            //   a. Let isRegExp be ? IsRegExp(regexp).
            //   b. If isRegExp is true, then
            //     i. Let flags be ? Get(regexp, "flags").
            //    ii. Perform ? RequireObjectCoercible(flags).
            //   iii. If ? ToString(flags) does not contain "g", throw a
            //        TypeError exception.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_JSAny(maybe_regexp),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiver(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        maybe_regexp,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            let heap_maybe_regexp =
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    maybe_regexp,
                    rt::EMPTY.as_ptr(),
                ));
            RegExpBuiltinsAssembler::BranchIfFastRegExpForMatch(
                &raw mut regexp_asm.base,
                context,
                TNode_HeapObject::new_JSAnyNotSmi(heap_maybe_regexp),
                &raw mut fast,
                &raw mut slow,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut fast);
            let is_global = RegExpBuiltinsAssembler::FastFlagGetter(
                &raw mut regexp_asm.base,
                CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSRegExp_JSRegExp(
                    &mut CodeAssembler::Cast_JSAnyNotSmi(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        heap_maybe_regexp,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                JSRegExp::kGlobal,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_global),
                &raw mut maybe_call_matcher,
                &raw mut throw_exception,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsRegExp(
                    &raw mut regexp_asm.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    TNode_JSAny::new_JSAnyNotSmi(heap_maybe_regexp),
                )),
                &raw mut maybe_call_matcher,
                goto_hint::kNone,
            );
            let flags = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base,
                context,
                TNode_JSAny::new_JSAnyNotSmi(heap_maybe_regexp),
                Handle_Name::new_InternalizedString(FactoryBase_Factory::flags_string(Isolate::factory(
                    CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler),
                )
                    as *mut FactoryBase_Factory)),
            ));
            // TODO(syg): Implement a RequireObjectCoercible with more flexible error
            // messages.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(&raw mut (*this).base.base, flags)),
                &raw mut throw_flags_exception,
                goto_hint::kNone,
            );
            let flags_string = CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, flags);
            let global_char_string =
                CodeAssembler::StringConstant(&raw mut (*this).base.base.base_CodeAssembler, c"g".as_ptr());
            let global_ix = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_c04c(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::StringIndexOf,
                    TNode_Object::new_Context(context),
                    flags_string,
                    global_char_string,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                ),
                rt::EMPTY.as_ptr(),
            ));
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    global_ix,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, -1),
                )),
                &raw mut throw_exception,
                &raw mut maybe_call_matcher,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut throw_exception);
            CodeStubAssembler::ThrowTypeError(
                &raw mut (*this).base.base,
                context,
                message_template::kRegExpGlobalInvokedOnNonGlobal,
                method_name,
                std::ptr::null::<i8>(),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut throw_flags_exception);
            CodeStubAssembler::ThrowTypeError(
                &raw mut (*this).base.base,
                context,
                message_template::kStringMatchAllNullOrUndefinedFlags,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut maybe_call_matcher);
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
                rt::large_temp!(t_1, __Cr_function_fn_d0930);
                rt::large_temp!(t_2, __Cr_function_fn_b4b16);
                StringBuiltinsAssembler::MaybeCallFunctionAtSymbol(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    maybe_regexp,
                    TNode_Object::new_JSAny(receiver),
                    FactoryBase_Factory::match_all_symbol(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    )) as *mut FactoryBase_Factory),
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
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        // 3. Let S be ? ToString(O).
        let s =
            CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(receiver));
        // 4. Let rx be ? RegExpCreate(R, "g").
        let rx = TorqueGeneratedExportedMacrosAssembler::RegExpCreate_TNode_NativeContext(
            &raw mut regexp_asm.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            native_context,
            maybe_regexp,
            CodeAssembler::StringConstant(&raw mut (*this).base.base.base_CodeAssembler, c"g".as_ptr()),
        );
        // 5. Return ? Invoke(rx, %Symbol.matchAll%, « S »).
        let match_all_func = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            rx,
            Handle_Name::new_Symbol(FactoryBase_Factory::match_all_symbol(Isolate::factory(CodeAssembler::isolate(
                &raw const (*this).base.base.base_CodeAssembler,
            )) as *mut FactoryBase_Factory)),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSAny(CodeStubAssembler::Call_Object_TNode_String_(
                &raw mut (*this).base.base,
                context,
                match_all_func,
                rx,
                s,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523 {
    pub this_: *mut StringPrototypeMatchAllAssembler,
    pub receiver: *mut TNode_JSAny,
    pub context: *mut TNode_Context,
    pub native_context: *mut TNode_NativeContext,
    pub maybe_regexp: *mut TNode_JSAny,
}

impl StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1523 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // MaybeCallFunctionAtSymbol guarantees fast path is chosen only if
        // maybe_regexp is a fast regexp and receiver is a string.
        let s = CodeAssembler_CheckedNode_JSAny_1::to_TNode_String__String_(&mut CodeAssembler::Cast_JSAny(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            *(*this).receiver,
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode_Object::new_JSAny(TorqueGeneratedExportedMacrosAssembler::RegExpPrototypeMatchAllImpl(
                &raw mut (*(*this).this_).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                *(*this).context,
                *(*this).native_context,
                *(*this).maybe_regexp,
                TNode_JSAny::new_String_(s),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531 {
    pub this_: *mut StringPrototypeMatchAllAssembler,
    pub context: TNode_Context,
    pub maybe_regexp: TNode_JSAny,
    pub receiver: TNode_JSAny,
}

impl StringPrototypeMatchAllAssembler_GenerateStringPrototypeMatchAllImpl_Lambda_1531 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode_Object) {
        CodeAssembler::Return_TNode_Object(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode_Object::new_JSAny(CodeStubAssembler::Call_Object_TNode_JSAny(
                &raw mut (*(*this).this_).base.base,
                (*this).context,
                fn_,
                (*this).maybe_regexp,
                (*this).receiver,
            )),
        );
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn StringToArray(
        this: *mut Self,
        context: TNode_NativeContext,
        subject_string: TNode_String_,
        subject_length: TNode_Smi,
        limit_number: TNode_Number,
    ) -> TNode_JSArray {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut fill_thehole_and_call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fill_thehole_and_call_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _fill_thehole_and_call_runtime = rt::guard(&raw mut fill_thehole_and_call_runtime);
        let mut result_array = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut result_array, &raw mut (*this).base.base_CodeAssembler);
        let _result_array = rt::guard(&raw mut result_array);
        let instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_String_(subject_string),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsOneByteStringInstanceType(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        // Try to use cached one byte characters.
        {
            let length_smi: TNode_Smi = {
                rt::large_temp!(t_1, __Cr_function_fn_2a477);
                rt::large_temp!(t_2, __Cr_function_fn_2a477);
                CodeStubAssembler::Select_Smi(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Number(limit_number),
                    ),
                    {
                        __Cr_function_fn_2a477::__Cr_ctor_Lambda_void_Lambda_647_3c51e(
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
                        __Cr_function_fn_2a477::__Cr_ctor_Lambda_void_Lambda_647_cad42(
                            t_2.p(),
                            StringBuiltinsAssembler_StringToArray_Lambda_1578 { subject_length },
                        );
                        t_2.live()
                    },
                    branch_hint::kNone,
                )
            };
            let length = CodeStubAssembler::SmiToIntPtr(this as *mut CodeStubAssembler, length_smi);
            let mut to_direct = rt::room!(ToDirectStringAssembler);
            ToDirectStringAssembler::ctor(
                &raw mut to_direct,
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
                subject_string,
                base_Flags_Flag_u32_94056::new(),
            );
            let _to_direct = rt::guard(&raw mut to_direct);
            ToDirectStringAssembler::TryToDirect(&raw mut to_direct, &raw mut call_runtime);
            // The extracted direct string may be two-byte even though the wrapping
            // string is one-byte.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(ToDirectStringAssembler::IsOneByte(&raw mut to_direct)),
                &raw mut call_runtime,
                goto_hint::kNone,
            );
            let mut elements = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::AllocateFixedArray_IntPtrT(
                        this as *mut CodeStubAssembler,
                        PACKED_ELEMENTS,
                        length,
                        Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                        optional_TNode_Map::new(nullopt),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // The allocation above may have internalized a shared subject, forwarding
            // it to a ThinString or freeing an external resource, which would leave
            // the pointer below pointing at unrelated heap data.
            ToDirectStringAssembler::BailIfTransitioned(&raw mut to_direct, &raw mut fill_thehole_and_call_runtime);
            // Don't allocate anything while {string_data} is live!
            let mut string_data =
                ToDirectStringAssembler::PointerToData(&raw mut to_direct, &raw mut fill_thehole_and_call_runtime);
            let mut string_data_offset = ToDirectStringAssembler::offset(&raw mut to_direct);
            {
                rt::large_temp!(t_3, __Cr_function_fn_dc6de);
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
            TypedCodeAssemblerVariable_JSArray::op_assign(
                &raw mut result_array,
                CodeStubAssembler::AllocateJSArray_TNode_Map(
                    this as *mut CodeStubAssembler,
                    array_map,
                    TNode_FixedArrayBase::new_FixedArray(elements),
                    length_smi,
                    optional_TNode_AllocationSite::new(nullopt),
                    JSArray::kHeaderSize,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fill_thehole_and_call_runtime);
            CodeStubAssembler::FillFixedArrayWithValue_IntPtrT(
                this as *mut CodeStubAssembler,
                PACKED_ELEMENTS,
                elements,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                length,
                root_index::kTheHoleValue,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut call_runtime);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        TypedCodeAssemblerVariable_JSArray::op_assign(
            &raw mut result_array,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_20a4(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringToArray,
                    TNode_Object::new_NativeContext(context),
                    subject_string,
                    limit_number,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_JSArray::value(&raw const result_array)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringToArray_Lambda_1577 {
    pub this_: *mut StringBuiltinsAssembler,
    pub limit_number: TNode_Number,
    pub subject_length: TNode_Smi,
}

impl StringBuiltinsAssembler_StringToArray_Lambda_1577 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Smi {
        CodeStubAssembler::SmiMin(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Number_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Number(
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
    pub subject_length: TNode_Smi,
}

impl StringBuiltinsAssembler_StringToArray_Lambda_1578 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Smi { (*this).subject_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_StringToArray_Lambda_1602 {
    pub this_: *mut StringBuiltinsAssembler,
    pub string_data: *mut TNode_RawPtrT,
    pub string_data_offset: *mut TNode_IntPtrT,
    pub elements: *mut TNode_FixedArray,
}

impl StringBuiltinsAssembler_StringToArray_Lambda_1602 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let char_code = CodeAssembler::Load_Uint8T_TNode_WordT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*(*this).string_data).to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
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
            TNode_Object::new_String_(entry),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
    }
}

impl Generate {
    pub unsafe fn StringPrototypeSplit(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringPrototypeSplitAssembler);
        StringPrototypeSplitAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeSplit".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1643,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringPrototypeSplit);
        StringPrototypeSplitAssembler::GenerateStringPrototypeSplitImpl(&raw mut assembler);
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
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_StringPrototypeSplit_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(&raw mut args, &raw mut (*this).base.base, argc);
        let mut receiver = CodeStubArguments::GetReceiver(&raw const args);
        let separator = CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kSeparatorArg);
        let limit = CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kLimitArg);
        let mut context = Self::Parameter_NativeContext(
            this,
            Builtin_StringPrototypeSplit_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00144.p() }),
        );
        let smi_zero = CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(context),
            receiver,
            c"String.prototype.split".as_ptr(),
        );
        // Redirect to splitter method if {separator} is an Object and
        // {separator[@@split]} is not undefined.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            let if_regexp_call = StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665 {
                args: &raw mut args,
                this_: this,
                context: &raw mut context,
                separator: &raw const separator,
                receiver: &raw mut receiver,
                limit: &raw const limit,
            };
            let if_generic_call = StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669 {
                args: &raw mut args,
                this_: this,
                context: &raw mut context,
                separator: &raw const separator,
                receiver: &raw mut receiver,
                limit: &raw const limit,
            };
            {
                rt::large_temp!(t_1, __Cr_function_fn_d0930);
                rt::large_temp!(t_2, __Cr_function_fn_b4b16);
                StringBuiltinsAssembler::MaybeCallFunctionAtSymbol(
                    this as *mut StringBuiltinsAssembler,
                    TNode_Context::new_NativeContext(context),
                    separator,
                    TNode_Object::new_JSAny(receiver),
                    FactoryBase_Factory::split_symbol(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    )) as *mut FactoryBase_Factory),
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
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        let subject_string = CodeStubAssembler::ToString_Inline(
            &raw mut (*this).base.base,
            TNode_Context::new_NativeContext(context),
            TNode_Object::new_JSAny(receiver),
        );
        let limit_number: TNode_Number = {
            rt::large_temp!(t_3, __Cr_function_fn_67017);
            rt::large_temp!(t_4, __Cr_function_fn_67017);
            CodeStubAssembler::Select_Number(
                &raw mut (*this).base.base,
                CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode_Object::new_JSAny(limit),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5f9db.p() }),
                ),
                {
                    __Cr_function_fn_67017::__Cr_ctor_Lambda_void_Lambda_647_ea226(
                        t_3.p(),
                        StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1687 { this_: this },
                    );
                    t_3.live()
                },
                {
                    __Cr_function_fn_67017::__Cr_ctor_Lambda_void_Lambda_647_d8893(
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
            TNode_Context::new_NativeContext(context),
            TNode_Object::new_JSAny(separator),
        );
        let mut return_empty_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_empty_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_empty_array = rt::guard(&raw mut return_empty_array);
        let mut return_subject_as_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_subject_as_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_subject_as_array = rt::guard(&raw mut return_subject_as_array);
        // Shortcut for {limit} == 0.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_Number(limit_number),
                TNode_0ae0::new_Smi(smi_zero),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_69fd5.p() }),
            )),
            &raw mut return_empty_array,
            goto_hint::kNone,
        );
        // ECMA-262 says that if {separator} is undefined, the result should
        // be an array of size 1 containing the entire string.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                TNode_Object::new_JSAny(separator),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95ded.p() }),
            )),
            &raw mut return_subject_as_array,
            goto_hint::kNone,
        );
        // If the separator string is empty then return the elements in the subject.
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(&raw mut next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::LoadStringLengthAsSmi(&raw mut (*this).base.base, separator_string),
                    smi_zero,
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            let subject_length = CodeStubAssembler::LoadStringLengthAsSmi(&raw mut (*this).base.base, subject_string);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    subject_length,
                    smi_zero,
                )),
                &raw mut return_empty_array,
                goto_hint::kNone,
            );
            CodeStubArguments::PopAndReturn(
                &raw mut args,
                TNode_JSAny::new_JSArray(StringBuiltinsAssembler::StringToArray(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    subject_string,
                    subject_length,
                    limit_number,
                )),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next);
        }
        // Fast path for a separator that does not occur in the subject string.
        let first_index = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_c04c(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::StringIndexOf,
                TNode_Object::new_NativeContext(context),
                subject_string,
                separator_string,
                smi_zero,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut next_split = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut next_split,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _next_split = rt::guard(&raw mut next_split);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                &raw mut (*this).base.base,
                first_index,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, -1),
            )),
            &raw mut return_subject_as_array,
            &raw mut next_split,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next_split);
        let result = CodeAssembler::CallRuntime_JSAny_dbcf(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kStringSplit,
            TNode_Object::new_NativeContext(context),
            subject_string,
            separator_string,
            limit_number,
            first_index,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_empty_array);
        let kind: ElementsKind = PACKED_ELEMENTS;
        let native_context =
            CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, TNode_Context::new_NativeContext(context));
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, kind, native_context);
        let length = smi_zero;
        let capacity = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        let result = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
            &raw mut (*this).base.base,
            kind,
            array_map,
            capacity,
            length,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_JSArray(result));
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_subject_as_array);
        let kind: ElementsKind = PACKED_ELEMENTS;
        let native_context =
            CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, TNode_Context::new_NativeContext(context));
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, kind, native_context);
        let length = CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1);
        let capacity = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1);
        let result = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
            &raw mut (*this).base.base,
            kind,
            array_map,
            capacity,
            length,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        let fixed_array = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
            &mut CodeAssembler::Cast_FixedArrayBase(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadElements(&raw mut (*this).base.base, TNode_JSObject::new_JSArray(result)),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            fixed_array,
            0,
            TNode_Object::new_String_(subject_string),
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_JSArray(result));
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(
        this: *mut Self,
        index: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_NativeContext {
        CodeAssembler::Parameter_NativeContext(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::ctor(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665 {
    pub args: *mut CodeStubArguments,
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: *mut TNode_NativeContext,
    pub separator: *const TNode_JSAny,
    pub receiver: *mut TNode_JSAny,
    pub limit: *const TNode_JSAny,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1665 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeStubArguments::PopAndReturn(
            (*this).args,
            CodeAssembler::CallBuiltin_JSAny_7ddb(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                builtin::RegExpSplit,
                TNode_Object::new_NativeContext(*(*this).context),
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
    pub context: *mut TNode_NativeContext,
    pub separator: *const TNode_JSAny,
    pub receiver: *mut TNode_JSAny,
    pub limit: *const TNode_JSAny,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1669 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode_Object) {
        CodeStubArguments::PopAndReturn(
            (*this).args,
            CodeStubAssembler::Call_Object_TNode_JSAny_TNode_JSAny(
                &raw mut (*(*this).this_).base.base,
                TNode_Context::new_NativeContext(*(*this).context),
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
    pub context: TNode_NativeContext,
    pub limit: TNode_JSAny,
}

impl StringPrototypeSplitAssembler_GenerateStringPrototypeSplitImpl_Lambda_1688 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        CodeStubAssembler::ToUint32(
            &raw mut (*(*this).this_).base.base,
            TNode_Context::new_NativeContext((*this).context),
            TNode_Object::new_JSAny((*this).limit),
        )
    }
}

impl Generate {
    pub unsafe fn StringSubstring(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringSubstringAssembler);
        StringSubstringAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringSubstring".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1762,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringSubstring);
        StringSubstringAssembler::GenerateStringSubstringImpl(&raw mut assembler);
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
            TNode_Object::new_String_(StringBuiltinsAssembler::SubString(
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
    ) -> TNode_String_ {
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
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuiltinsAssembler::dtor(this as *mut StringBuiltinsAssembler); }
}

impl StringBuiltinsAssembler {
    // Return the |word32| codepoint at {index}. Supports SeqStrings and
    // ExternalStrings.
    // TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn LoadSurrogatePairAt(
        this: *mut Self,
        string: TNode_String_,
        length: TNode_IntPtrT,
        index: TNode_IntPtrT,
        encoding: UnicodeEncoding,
    ) -> TNode_Int32T {
        let mut handle_surrogate_pair = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut handle_surrogate_pair,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _handle_surrogate_pair = rt::guard(&raw mut handle_surrogate_pair);
        let mut return_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(&raw mut return_result);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut var_trail = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var_trail, &raw mut (*this).base.base_CodeAssembler);
        let _var_trail = rt::guard(&raw mut var_trail);
        TypedCodeAssemblerVariable_Int32T::op_assign(
            &raw mut var_result,
            TNode_Int32T::new_Uint16T(CodeStubAssembler::StringCharCodeAt(
                this as *mut CodeStubAssembler,
                string,
                CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_IntPtrT(index)),
            )),
        );
        TypedCodeAssemblerVariable_Int32T::op_assign(
            &raw mut var_trail,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32NotEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Int32T::value(&raw const var_result),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xD800,
                )),
            )),
            &raw mut return_result,
            goto_hint::kNone,
        );
        let next_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(next_index),
                TNode_WordT::new_IntPtrT(length),
            )),
            &raw mut return_result,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Int32T::op_assign(
            &raw mut var_trail,
            TNode_Int32T::new_Uint16T(CodeStubAssembler::StringCharCodeAt(
                this as *mut CodeStubAssembler,
                string,
                CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_IntPtrT(next_index)),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Int32T::value(&raw const var_trail),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xDC00,
                )),
            )),
            &raw mut handle_surrogate_pair,
            &raw mut return_result,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut handle_surrogate_pair);
        let lead = TypedCodeAssemblerVariable_Int32T::value(&raw const var_result);
        let trail = TypedCodeAssemblerVariable_Int32T::value(&raw const var_trail);
        match encoding {
            unicode_encoding::UTF16 => {
                TypedCodeAssemblerVariable_Int32T::op_assign(
                    &raw mut var_result,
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
                TypedCodeAssemblerVariable_Int32T::op_assign(
                    &raw mut var_result,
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
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_result);
        TypedCodeAssemblerVariable_Int32T::value(&raw const var_result)
    }

    pub unsafe fn HasUnpairedSurrogate(
        this: *mut Self,
        string: TNode_String_,
        if_indirect: *mut CodeAssemblerLabel,
    ) -> TNode_BoolT {
        let instance_type =
            CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, TNode_HeapObject::new_String_(string));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Int32T::new_Uint16T(instance_type),
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (kIsIndirectStringMask | kUncachedExternalStringMask) as i32,
                    ),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            if_indirect,
            goto_hint::kNone,
        );
        let string_data = Self::DirectStringData(this, string, TNode_Word32T::new_Uint16T(instance_type));
        let length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string);
        let has_unpaired_surrogate = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::has_unpaired_surrogate(),
        );
        CodeAssembler::UncheckedCast_BoolT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_f659(
                &raw mut (*this).base.base_CodeAssembler,
                has_unpaired_surrogate.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::Uint32()),
                __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                    MachineType::Pointer(),
                    string_data,
                ),
                __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                    MachineType::IntPtr(),
                    length,
                ),
            ),
        )
    }

    pub unsafe fn ReplaceUnpairedSurrogates(
        this: *mut Self,
        source: TNode_String_,
        dest: TNode_String_,
        if_indirect: *mut CodeAssemblerLabel,
    ) {
        let source_instance_type =
            CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, TNode_HeapObject::new_String_(source));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Int32T::new_Uint16T(source_instance_type),
                    CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (kIsIndirectStringMask | kUncachedExternalStringMask) as i32,
                    ),
                )),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            if_indirect,
            goto_hint::kNone,
        );
        let source_data = Self::DirectStringData(this, source, TNode_Word32T::new_Uint16T(source_instance_type));
        let dest_data = Self::DirectStringData(
            this,
            dest,
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                SEQ_TWO_BYTE_STRING_TYPE as i32,
            )),
        );
        let length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, source);
        let replace_unpaired_surrogates = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::replace_unpaired_surrogates(),
        );
        CodeAssembler::CallCFunction_f5fa(
            &raw mut (*this).base.base_CodeAssembler,
            replace_unpaired_surrogates.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::Pointer()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                source_data,
            ),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                dest_data,
            ),
            __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                MachineType::IntPtr(),
                length,
            ),
        );
    }

    pub unsafe fn BranchIfStringPrimitiveWithNoCustomIteration(
        this: *mut Self,
        object: TNode_JSAnyNotSmi,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSAnyNotSmi(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check that the String iterator hasn't been modified in a way that would
        // affect iteration.
        let protector_cell = CodeStubAssembler::StringIteratorProtectorConstant(this as *mut CodeStubAssembler);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_PropertyCell(protector_cell),
                    offset_of!(PropertyCell, value_) as i32,
                )),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(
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

    // LINT.IfChange
    pub unsafe fn CopyStringCharacters_RawPtrT(
        this: *mut Self,
        mut from_string: TNode_RawPtrT,
        mut to_string: TNode_String_,
        from_index: TNode_IntPtrT,
        to_index: TNode_IntPtrT,
        character_count: TNode_IntPtrT,
        from_encoding: String__Encoding,
        to_encoding: String__Encoding,
    ) {
        // from_string could be either a String or a RawPtrT in the case we pass in
        // faked sequential strings when handling external subject strings.
        let from_one_byte: bool = from_encoding as i32 == String_::ONE_BYTE_ENCODING as i32;
        let to_one_byte: bool = to_encoding as i32 == String_::ONE_BYTE_ENCODING as i32;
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
        let header_size: i32 = SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag);
        let from_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            from_index,
            from_kind,
            header_size,
        );
        let to_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            to_index,
            to_kind,
            header_size,
        );
        let byte_count = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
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
        let mut current_to_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut current_to_offset,
            to_offset,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _current_to_offset = rt::guard(&raw mut current_to_offset);
        let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut current_to_offset as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        let mut to_index_constant: i32 = 0;
        let mut from_index_constant: i32 = 0;
        let mut index_same: bool = from_encoding as i32 == to_encoding as i32
            && (from_index.to_Node_ptr() == to_index.to_Node_ptr()
                || (CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_IntPtrT(from_index),
                    &raw mut from_index_constant,
                ) && CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_IntPtrT(to_index),
                    &raw mut to_index_constant,
                ) && from_index_constant == to_index_constant));
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_5bf04(
                t_1.p(),
                StringBuiltinsAssembler_CopyStringCharacters_RawPtrT_Lambda {
                    type_: &raw mut type_,
                    from_string: &raw mut from_string,
                    this_: this,
                    rep: &raw mut rep,
                    to_string: &raw mut to_string,
                    index_same: &raw mut index_same,
                    current_to_offset: &raw mut current_to_offset,
                    to_increment: &raw mut to_increment,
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
        mut from_string: TNode_String_,
        mut to_string: TNode_String_,
        from_index: TNode_IntPtrT,
        to_index: TNode_IntPtrT,
        character_count: TNode_IntPtrT,
        from_encoding: String__Encoding,
        to_encoding: String__Encoding,
    ) {
        // from_string could be either a String or a RawPtrT in the case we pass in
        // faked sequential strings when handling external subject strings.
        let from_one_byte: bool = from_encoding as i32 == String_::ONE_BYTE_ENCODING as i32;
        let to_one_byte: bool = to_encoding as i32 == String_::ONE_BYTE_ENCODING as i32;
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
        let header_size: i32 = SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag);
        let from_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            from_index,
            from_kind,
            header_size,
        );
        let to_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            this as *mut CodeStubAssembler,
            to_index,
            to_kind,
            header_size,
        );
        let byte_count = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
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
        let mut current_to_offset = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut current_to_offset,
            to_offset,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _current_to_offset = rt::guard(&raw mut current_to_offset);
        let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[&raw mut current_to_offset as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        let mut to_index_constant: i32 = 0;
        let mut from_index_constant: i32 = 0;
        let mut index_same: bool = from_encoding as i32 == to_encoding as i32
            && (from_index.to_Node_ptr() == to_index.to_Node_ptr()
                || (CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_IntPtrT(from_index),
                    &raw mut from_index_constant,
                ) && CodeAssembler::TryToInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_IntPtrT(to_index),
                    &raw mut to_index_constant,
                ) && from_index_constant == to_index_constant));
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_2022b(
                t_1.p(),
                StringBuiltinsAssembler_CopyStringCharacters_String__Lambda {
                    type_: &raw mut type_,
                    from_string: &raw mut from_string,
                    this_: this,
                    rep: &raw mut rep,
                    to_string: &raw mut to_string,
                    index_same: &raw mut index_same,
                    current_to_offset: &raw mut current_to_offset,
                    to_increment: &raw mut to_increment,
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
pub struct StringBuiltinsAssembler_CopyStringCharacters_RawPtrT_Lambda {
    pub type_: *mut MachineType,
    pub from_string: *mut TNode_RawPtrT,
    pub this_: *mut StringBuiltinsAssembler,
    pub rep: *mut MachineRepresentation,
    pub to_string: *mut TNode_String_,
    pub index_same: *mut bool,
    pub current_to_offset: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub to_increment: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_CopyStringCharacters_String__Lambda {
    pub type_: *mut MachineType,
    pub from_string: *mut TNode_String_,
    pub this_: *mut StringBuiltinsAssembler,
    pub rep: *mut MachineRepresentation,
    pub to_string: *mut TNode_String_,
    pub index_same: *mut bool,
    pub current_to_offset: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub to_increment: *mut i32,
}

impl StringBuiltinsAssembler_CopyStringCharacters_RawPtrT_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        let value = CodeAssembler::Load_Node_ptr(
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
                TypedCodeAssemblerVariable_IntPtrT::value((*this).current_to_offset)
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

impl StringBuiltinsAssembler_CopyStringCharacters_String__Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        let value = CodeAssembler::Load_Node_ptr(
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
                TypedCodeAssemblerVariable_IntPtrT::value((*this).current_to_offset)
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
    // A wrapper around CopyStringCharacters which determines the correct string
    // encoding, allocates a corresponding sequential string, and then copies the
    // given character range using CopyStringCharacters.
    // |from_string| must be a sequential string.
    // 0 <= |from_index| <= |from_index| + |character_count| < from_string.length.
    // |character_count| > 0.
    pub unsafe fn AllocAndCopyStringCharacters_RawPtrT(
        this: *mut Self,
        mut from: TNode_RawPtrT,
        mut tagged_source: TNode_String_,
        from_is_one_byte: TNode_BoolT,
        from_index: TNode_IntPtrT,
        character_count: TNode_IntPtrT,
        mut if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode_String_ {
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        let mut one_byte_sequential = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut one_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _one_byte_sequential = rt::guard(&raw mut one_byte_sequential);
        let mut two_byte_sequential = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut two_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _two_byte_sequential = rt::guard(&raw mut two_byte_sequential);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let bail_if_source_transitioned = StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2007 {
            this_: this,
            tagged_source: &raw mut tagged_source,
            if_bailout: &raw mut if_bailout,
        };
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(from_is_one_byte),
            &raw mut one_byte_sequential,
            &raw mut two_byte_sequential,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut one_byte_sequential);
        let result = TNode_String_::new_SeqOneByteString(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2007::call(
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
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, result);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                this as *mut CodeStubAssembler,
                from_index,
                UINT16_ELEMENTS,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag),
            );
            let end_offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                start_offset,
                CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                    this as *mut CodeStubAssembler,
                    character_count,
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                end_offset,
                CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 8),
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            let mut var_cursor = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_cursor,
                start_offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_cursor = rt::guard(&raw mut var_cursor);
            let mut raw_from = TNode_RawPtrT::new();
            raw_from = from;
            let mut first_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut first_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _first_loop = rt::guard(&raw mut first_loop);
            let mut second_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut second_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _second_loop = rt::guard(&raw mut second_loop);
            let mut twobyte = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut twobyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _twobyte = rt::guard(&raw mut twobyte);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(start_offset),
                    TNode_WordT::new_IntPtrT(eight_char_loop_end),
                )),
                &raw mut first_loop,
                &raw mut second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut first_loop);
            let chunk = CodeAssembler::RawPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                raw_from,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_cursor),
            );
            let c1 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
            ));
            let c2 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2)),
            ));
            let mut bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, c1, c2);
            let c3 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 4)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c3);
            let c4 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 6)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c4);
            let c5 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 8)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c5);
            let c6 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 10)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c6);
            let c7 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 12)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c7);
            let c8 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 14)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c8);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(bits),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                &raw mut twobyte,
                goto_hint::kNone,
            );
            CodeStubAssembler::Increment_IntPtrT(
                this as *mut CodeStubAssembler,
                &raw mut var_cursor,
                (8 * size_of::<u16>()) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_cursor)),
                    TNode_WordT::new_IntPtrT(eight_char_loop_end),
                )),
                &raw mut first_loop,
                &raw mut second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut second_loop);
            let mut var_bits = rt::room!(TypedCodeAssemblerVariable_Uint32T);
            TypedCodeAssemblerVariable_Uint32T::ctor_TNode_Uint32T(
                &raw mut var_bits,
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_bits = rt::guard(&raw mut var_bits);
            let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[&raw mut var_bits as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            rt::large!(one_char_loop, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_9cac4(
                one_char_loop,
                StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2087 {
                    from: &raw mut from,
                    this_: this,
                    var_bits: &raw mut var_bits,
                },
            );
            let _one_char_loop = rt::guard(one_char_loop);
            CodeStubAssembler::internal_BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TypedC_d8a8e(
                this as *mut CodeStubAssembler,
                &raw const vars,
                &raw mut var_cursor,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const var_bits)),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                &raw mut twobyte,
                goto_hint::kNone,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode_String_::new_SeqOneByteString(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2007::call(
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
            TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut twobyte);
            let result = TNode_String_::new_SeqTwoByteString(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2007::call(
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
            TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        TypedCodeAssemblerVariable_String_::value(&raw const var_result)
    }

    pub unsafe fn AllocAndCopyStringCharacters_String_(
        this: *mut Self,
        mut from: TNode_String_,
        mut tagged_source: TNode_String_,
        from_is_one_byte: TNode_BoolT,
        from_index: TNode_IntPtrT,
        character_count: TNode_IntPtrT,
        mut if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode_String_ {
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        let mut one_byte_sequential = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut one_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _one_byte_sequential = rt::guard(&raw mut one_byte_sequential);
        let mut two_byte_sequential = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut two_byte_sequential,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _two_byte_sequential = rt::guard(&raw mut two_byte_sequential);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let bail_if_source_transitioned = StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2007 {
            this_: this,
            tagged_source: &raw mut tagged_source,
            if_bailout: &raw mut if_bailout,
        };
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(from_is_one_byte),
            &raw mut one_byte_sequential,
            &raw mut two_byte_sequential,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut one_byte_sequential);
        let result = TNode_String_::new_SeqOneByteString(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2007::call(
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
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, result);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                this as *mut CodeStubAssembler,
                from_index,
                UINT16_ELEMENTS,
                SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString().wrapping_sub(kHeapObjectTag),
            );
            let end_offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                start_offset,
                CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                    this as *mut CodeStubAssembler,
                    character_count,
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                end_offset,
                CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 8),
                    UINT16_ELEMENTS,
                    0,
                ),
            );
            let mut var_cursor = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_cursor,
                start_offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_cursor = rt::guard(&raw mut var_cursor);
            let mut raw_from = TNode_RawPtrT::new();
            raw_from = CodeAssembler::ReinterpretCast_RawPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::BitcastTaggedToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_String_(from),
                )
                .to_Node_ptr(),
            );
            let mut first_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut first_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _first_loop = rt::guard(&raw mut first_loop);
            let mut second_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut second_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_cursor as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _second_loop = rt::guard(&raw mut second_loop);
            let mut twobyte = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut twobyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _twobyte = rt::guard(&raw mut twobyte);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(start_offset),
                    TNode_WordT::new_IntPtrT(eight_char_loop_end),
                )),
                &raw mut first_loop,
                &raw mut second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut first_loop);
            let chunk = CodeAssembler::RawPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                raw_from,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_cursor),
            );
            let c1 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
            ));
            let c2 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2)),
            ));
            let mut bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, c1, c2);
            let c3 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 4)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c3);
            let c4 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 6)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c4);
            let c5 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 8)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c5);
            let c6 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 10)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c6);
            let c7 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 12)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c7);
            let c8 = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                chunk.to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 14)),
            ));
            bits = CodeAssembler::Word32Or_TNode_Uint32T(&raw mut (*this).base.base_CodeAssembler, bits, c8);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(bits),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                &raw mut twobyte,
                goto_hint::kNone,
            );
            CodeStubAssembler::Increment_IntPtrT(
                this as *mut CodeStubAssembler,
                &raw mut var_cursor,
                (8 * size_of::<u16>()) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_cursor)),
                    TNode_WordT::new_IntPtrT(eight_char_loop_end),
                )),
                &raw mut first_loop,
                &raw mut second_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut second_loop);
            let mut var_bits = rt::room!(TypedCodeAssemblerVariable_Uint32T);
            TypedCodeAssemblerVariable_Uint32T::ctor_TNode_Uint32T(
                &raw mut var_bits,
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_bits = rt::guard(&raw mut var_bits);
            let vars = ZoneVector_CodeAssemblerVariable_ptr::new_initializer_list_CodeAssemblerVariable_ptr(
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[&raw mut var_bits as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            rt::large!(one_char_loop, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_2c2a8(
                one_char_loop,
                StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2087 {
                    from: &raw mut from,
                    this_: this,
                    var_bits: &raw mut var_bits,
                },
            );
            let _one_char_loop = rt::guard(one_char_loop);
            CodeStubAssembler::internal_BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TypedC_d8a8e(
                this as *mut CodeStubAssembler,
                &raw const vars,
                &raw mut var_cursor,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const var_bits)),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0xFF,
                    )),
                )),
                &raw mut twobyte,
                goto_hint::kNone,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode_String_::new_SeqOneByteString(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2007::call(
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
            TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut twobyte);
            let result = TNode_String_::new_SeqTwoByteString(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2007::call(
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
            TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, result);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        TypedCodeAssemblerVariable_String_::value(&raw const var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2007 {
    pub this_: *mut StringBuiltinsAssembler,
    pub tagged_source: *mut TNode_String_,
    pub if_bailout: *mut *mut CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2007 {
    pub this_: *mut StringBuiltinsAssembler,
    pub tagged_source: *mut TNode_String_,
    pub if_bailout: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2007 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsExternalStringMap(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode_HeapObject::new_String_(*(*this).tagged_source),
                ),
            )),
            *(*this).if_bailout,
            goto_hint::kNone,
        );
    }
}

impl StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2007 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSequentialString(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_HeapObject::new_String_(*(*this).tagged_source),
            )),
            *(*this).if_bailout,
            goto_hint::kNone,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2087 {
    pub from: *mut TNode_RawPtrT,
    pub this_: *mut StringBuiltinsAssembler,
    pub var_bits: *mut TypedCodeAssemblerVariable_Uint32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2087 {
    pub from: *mut TNode_String_,
    pub this_: *mut StringBuiltinsAssembler,
    pub var_bits: *mut TypedCodeAssemblerVariable_Uint32T,
}

impl StringBuiltinsAssembler_AllocAndCopyStringCharacters_RawPtrT_Lambda_2087 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        let c = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*(*this).from).to_Node_ptr(),
            TNode_WordT::new_IntPtrT(offset),
        ));
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            (*this).var_bits,
            CodeAssembler::Word32Or_TNode_Uint32T(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Uint32T::value((*this).var_bits),
                c,
            ),
        );
    }
}

impl StringBuiltinsAssembler_AllocAndCopyStringCharacters_String__Lambda_2087 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode_IntPtrT) {
        let c = TNode_Uint32T::new_Uint16T(CodeAssembler::Load_Uint16T_TNode_WordT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*(*this).from).to_Node_ptr(),
            TNode_WordT::new_IntPtrT(offset),
        ));
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            (*this).var_bits,
            CodeAssembler::Word32Or_TNode_Uint32T(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Uint32T::value((*this).var_bits),
                c,
            ),
        );
    }
}

impl StringBuiltinsAssembler {
    // TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn SubString(
        this: *mut Self,
        string: TNode_String_,
        from: TNode_IntPtrT,
        to: TNode_IntPtrT,
    ) -> TNode_String_ {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor(&raw mut var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut to_direct = rt::room!(ToDirectStringAssembler);
        ToDirectStringAssembler::ctor(
            &raw mut to_direct,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            string,
            base_Flags_Flag_u32_94056::new(),
        );
        let _to_direct = rt::guard(&raw mut to_direct);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        let substr_length = CodeAssembler::IntPtrSub_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, to, from);
        let string_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string);
        let mut original_string_or_invalid_length = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut original_string_or_invalid_length,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _original_string_or_invalid_length = rt::guard(&raw mut original_string_or_invalid_length);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(substr_length),
                TNode_WordT::new_IntPtrT(string_length),
            )),
            &raw mut original_string_or_invalid_length,
            goto_hint::kNone,
        );
        // A real substring (substr_length < string_length).
        let mut empty = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut empty,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _empty = rt::guard(&raw mut empty);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(substr_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut empty,
            goto_hint::kNone,
        );
        let mut single_char = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut single_char,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _single_char = rt::guard(&raw mut single_char);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(substr_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1)),
            )),
            &raw mut single_char,
            goto_hint::kNone,
        );
        let direct_string = ToDirectStringAssembler::TryToDirect(&raw mut to_direct, &raw mut runtime);
        let offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            from,
            ToDirectStringAssembler::offset(&raw mut to_direct),
        );
        let is_one_byte = ToDirectStringAssembler::IsOneByte(&raw mut to_direct);
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        let mut external_string = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut external_string,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _external_string = rt::guard(&raw mut external_string);
        if FlagValues::string_slices.to_bool() {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(&raw mut next);
            // Short slice.  Copy instead of slicing.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(substr_length),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        SlicedString::kMinLength as isize,
                    )),
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            // Allocate new sliced string.
            let mut one_byte_slice = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut one_byte_slice,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _one_byte_slice = rt::guard(&raw mut one_byte_slice);
            let mut two_byte_slice = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut two_byte_slice,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _two_byte_slice = rt::guard(&raw mut two_byte_slice);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_one_byte),
                &raw mut one_byte_slice,
                &raw mut two_byte_slice,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut one_byte_slice);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_result,
                CodeStubAssembler::AllocateSlicedOneByteString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            substr_length,
                        )),
                    ),
                    direct_string,
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, offset),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut two_byte_slice);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_result,
                CodeStubAssembler::AllocateSlicedTwoByteString(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            this as *mut CodeStubAssembler,
                            substr_length,
                        )),
                    ),
                    direct_string,
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, offset),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Word32T(ToDirectStringAssembler::is_external(&raw mut to_direct)),
            &raw mut external_string,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            Self::AllocAndCopyStringCharacters_String_(
                this,
                direct_string,
                direct_string,
                is_one_byte,
                offset,
                substr_length,
                &raw mut runtime,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut external_string);
        let fake_sequential_string = ToDirectStringAssembler::PointerToString(&raw mut to_direct, &raw mut runtime);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            Self::AllocAndCopyStringCharacters_RawPtrT(
                this,
                fake_sequential_string,
                direct_string,
                is_one_byte,
                offset,
                substr_length,
                &raw mut runtime,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut empty);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::EmptyStringConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut single_char);
        let char_code = CodeStubAssembler::StringCharCodeAt(
            this as *mut CodeStubAssembler,
            string,
            CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_IntPtrT(from)),
        );
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            CodeStubAssembler::StringFromSingleCharCode_TNode_Uint16T(this as *mut CodeStubAssembler, char_code),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut original_string_or_invalid_length);
        // Equal length - check if {from, to} == {0, str.length}.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(from),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut runtime,
            goto_hint::kNone,
        );
        // Return the original string (substr_length == string_length).
        TypedCodeAssemblerVariable_String_::op_assign(&raw mut var_result, string);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut runtime);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_e793(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringSubstring,
                    TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
                    string,
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, from),
                    CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, to),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        TypedCodeAssemblerVariable_String_::value(&raw const var_result)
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
        string: TNode_String_,
        from: TNode_UintPtrT,
        to: TNode_UintPtrT,
    ) -> TNode_String_ {
        Self::SubString(
            this,
            string,
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(from)),
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(to)),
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
    pub unsafe fn SmiIsNegative(this: *mut Self, value: TNode_Smi) -> TNode_BoolT {
        CodeStubAssembler::SmiLessThan(
            this as *mut CodeStubAssembler,
            value,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        )
    }
}
