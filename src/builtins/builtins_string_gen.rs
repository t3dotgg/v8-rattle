// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string-gen.cc, src/builtins/builtins-string-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::roundtrip_command;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    Construct_2, __policy_func_144, function_100, function_104, function_2, function_6, function_91, function_95,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::{CopyStringCharactersValue, source_location};
use crate::lib::utility::make_pair;
use crate::src::base::flags::{Flags, FlagsFooEnum};
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Call_2;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32,
};
use crate::src::builtins::builtins_regexp_gen::{RegExpBuiltinsAssembler, RegExpMatchAllAssembler};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_104_VALUE, SOURCE_LOCATION_IMPL_1057_VALUE, SOURCE_LOCATION_IMPL_1134_VALUE,
    SOURCE_LOCATION_IMPL_1280_VALUE, SOURCE_LOCATION_IMPL_1405_VALUE, SOURCE_LOCATION_IMPL_1414_VALUE,
    SOURCE_LOCATION_IMPL_1434_VALUE, SOURCE_LOCATION_IMPL_1489_VALUE, SOURCE_LOCATION_IMPL_1518_VALUE,
    SOURCE_LOCATION_IMPL_1573_VALUE, SOURCE_LOCATION_IMPL_1601_VALUE, SOURCE_LOCATION_IMPL_1622_VALUE,
    SOURCE_LOCATION_IMPL_1631_VALUE, SOURCE_LOCATION_IMPL_1642_VALUE, SOURCE_LOCATION_IMPL_1658_VALUE,
    SOURCE_LOCATION_IMPL_1682_VALUE, SOURCE_LOCATION_IMPL_1720_VALUE, SOURCE_LOCATION_IMPL_1826_VALUE,
    SOURCE_LOCATION_IMPL_1924_VALUE, SOURCE_LOCATION_IMPL_1928_VALUE, SOURCE_LOCATION_IMPL_1934_VALUE,
    SOURCE_LOCATION_IMPL_1947_VALUE, SOURCE_LOCATION_IMPL_1955_VALUE, SOURCE_LOCATION_IMPL_1970_VALUE,
    SOURCE_LOCATION_IMPL_197_VALUE, SOURCE_LOCATION_IMPL_198_VALUE, SOURCE_LOCATION_IMPL_2028_VALUE,
    SOURCE_LOCATION_IMPL_208_VALUE, SOURCE_LOCATION_IMPL_20_VALUE, SOURCE_LOCATION_IMPL_337_VALUE,
    SOURCE_LOCATION_IMPL_363_VALUE, SOURCE_LOCATION_IMPL_393_VALUE, SOURCE_LOCATION_IMPL_473_VALUE,
    SOURCE_LOCATION_IMPL_488_VALUE, SOURCE_LOCATION_IMPL_496_VALUE, SOURCE_LOCATION_IMPL_511_VALUE,
    SOURCE_LOCATION_IMPL_565_VALUE, SOURCE_LOCATION_IMPL_635_VALUE, SOURCE_LOCATION_IMPL_775_VALUE,
    SOURCE_LOCATION_IMPL_816_VALUE, SOURCE_LOCATION_IMPL_863_VALUE, SOURCE_LOCATION_IMPL_873_VALUE,
    SOURCE_LOCATION_IMPL_878_VALUE, SOURCE_LOCATION_IMPL_901_VALUE, SOURCE_LOCATION_IMPL_908_VALUE,
    SOURCE_LOCATION_IMPL_946_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, DescriptorIndexNameValue, IndexAdvanceMode,
    PrototypeCheckAssembler, ToDirectStringAssembler,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::external_reference::{ExternalReference, SearchStringRaw};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_16, ArrayIncludesHoleyDoublesDescriptorParameterIndices_31,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_32, CompareNoContextDescriptorParameterIndices,
    StringAtAsStringDescriptorParameterIndices, StringEqualDescriptorParameterIndices,
    StringSubstringDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_in_bytes, element_size_log2_of};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, PHI_MACHINE_REPRESENTATION_OF_STRING, RawPtrT, TNode, TNodeNumber,
    TNodeSmiContext, Uint16T, Uint32T, UintPtrT, Word32T, Word64T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, MAX_UINT16, MAX_UINT32, TAGGED_SIZE, UnicodeEncoding};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerCheckedNodeNumber, CodeAssemblerLabel,
    CodeAssemblerLabelType, CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation, Parameter,
    TypedCodeAssemblerVariable, cast_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    IS_INDIRECT_STRING_MASK, IS_NOT_INTERNALIZED_MASK, SEQ_ONE_BYTE_STRING_TAG, SEQ_TWO_BYTE_STRING_TAG,
    STRING_ENCODING_MASK, STRING_REPRESENTATION_AND_ENCODING_MASK, STRING_REPRESENTATION_MASK, THIN_STRING_TAG_BIT,
    UNCACHED_EXTERNAL_STRING_MASK, kConsStringTag, kExternalStringTag, kInternalizedTag, kOneByteStringTag,
    kSeqStringTag, kThinStringTag, kTwoByteStringTag, kUncachedExternalStringTag,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String, StringEncoding,
    ThinString,
};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{Union, UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl StringBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringBuiltinsAssemblerStringComparison {
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    Compare,
}

impl StringBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn sub_string(
        this: *mut Self,
        string: TNode<String>,
        from: TNode<UintPtrT>,
        to: TNode<UintPtrT>,
    ) -> TNode<String> {
        Self::sub_string_int_ptr_t(
            this,
            string,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(from),
            ),
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(to),
            ),
        )
    }

    #[inline]
    pub unsafe fn smi_is_negative(this: *mut Self, value: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::smi_less_than(
            this as *mut CodeStubAssembler,
            value,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
        )
    }
}

impl rt::Destroy for StringBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringBuiltinsAssembler) { StringBuiltinsAssembler::destroy(this) }
}

impl StringBuiltinsAssembler {
    pub unsafe fn direct_string_data(
        this: *mut Self,
        string: TNode<String>,
        string_instance_type: TNode<Word32T>,
    ) -> TNode<RawPtrT> {
        // Compute the effective offset of the first character.
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_data = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_sequential = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_external = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_join = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word32_and_word32_t_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    string_instance_type,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        STRING_REPRESENTATION_MASK as i32,
                    )),
                ),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    kSeqStringTag as i32,
                )),
            )),
            if_sequential,
            if_external,
            BranchHint::None,
        );
        bind!(this, if_sequential);
        TypedCodeAssemblerVariable::<RawPtrT>::assign(
            var_data,
            CodeAssembler::raw_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::reinterpret_cast::<RawPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::bitcast_tagged_to_word(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Object>::from_t_node_string(string),
                    )
                    .to_node_ptr(),
                ),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize,
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_join);
        bind!(this, if_external);
        TypedCodeAssemblerVariable::<RawPtrT>::assign(
            var_data,
            CodeStubAssembler::load_external_string_resource_data_ptr(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<String, true>>::to_external_string_t_node(&mut CodeAssembler::cast_t_node::<
                    String,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    string,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_join);
        bind!(this, if_join);
        TypedCodeAssemblerVariable::<RawPtrT>::value(var_data)
    }

    pub unsafe fn call_search_string_raw<SubjectChar: Copy, PatternChar: Copy>(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT>
    where
        ExternalReference: SearchStringRaw<SubjectChar, PatternChar>,
    {
        let function_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            <ExternalReference as SearchStringRaw<SubjectChar, PatternChar>>::search_string_raw(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_intptr = MachineType::IntPtr();
        let result = CodeAssembler::unchecked_cast::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_machine_type_pair_machine_type_pair_node::<
                RawPtrT,
                IntPtrT,
                RawPtrT,
                IntPtrT,
                IntPtrT,
            >(
                &raw mut (*this).base.base_code_assembler,
                function_addr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_intptr),
                make_pair::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                make_pair::<MachineType, TNode<RawPtrT>>(type_ptr, subject_ptr),
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, subject_length),
                make_pair::<MachineType, TNode<RawPtrT>>(type_ptr, search_ptr),
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, search_length),
                make_pair::<MachineType, TNode<IntPtrT>>(type_intptr, start_position),
            ),
        );
        result
    }

    /// Copies |character_count| elements from |from_string| to |to_string|
    /// starting at the |from_index|'th character. |from_string| and |to_string|
    /// can either be one-byte strings or two-byte strings, although if
    /// |from_string| is two-byte, then |to_string| must be two-byte.
    /// |from_index|, |to_index| and |character_count| must be intptr_ts s.t. 0 <=
    /// |from_index| <= |from_index| + |character_count| <= from_string.length and
    /// 0 <= |to_index| <= |to_index| + |character_count| <= to_string.length.
    /// LINT.IfChange
    pub unsafe fn copy_string_characters<T: Copy>(
        this: *mut Self,
        mut from_string: TNode<T>,
        mut to_string: TNode<String>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        from_encoding: StringEncoding,
        to_encoding: StringEncoding,
    ) where
        T: CopyStringCharactersValue,
        __policy_func_144: Construct_2<CopyStringCharactersClosure<T>>,
    {
        // from_string could be either a String or a RawPtrT in the case we pass in
        // faked sequential strings when handling external subject strings.
        let from_one_byte = matches!(from_encoding, StringEncoding::ONE_BYTE_ENCODING);
        let to_one_byte = matches!(to_encoding, StringEncoding::ONE_BYTE_ENCODING);
        CodeAssembler::comment_i8(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"CopyStringCharacters ".as_ptr(),
                SourceLocation::current(source_location { __ptr: <T as CopyStringCharactersValue>::value().p() }),
            ),
            if from_one_byte { rt::literal(b"ONE_BYTE_ENCODING\0") } else { rt::literal(b"TWO_BYTE_ENCODING\0") },
            rt::literal(b" -> \0"),
            if to_one_byte { rt::literal(b"ONE_BYTE_ENCODING\0") } else { rt::literal(b"TWO_BYTE_ENCODING\0") },
        );
        let from_kind: ElementsKind =
            if from_one_byte { ElementsKind::UINT8_ELEMENTS } else { ElementsKind::UINT16_ELEMENTS };
        let to_kind: ElementsKind =
            if to_one_byte { ElementsKind::UINT8_ELEMENTS } else { ElementsKind::UINT16_ELEMENTS };
        let header_size = SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG);
        let from_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            this as *mut CodeStubAssembler,
            from_index,
            from_kind,
            header_size,
        );
        let to_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            this as *mut CodeStubAssembler,
            to_index,
            to_kind,
            header_size,
        );
        let byte_count = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            this as *mut CodeStubAssembler,
            character_count,
            from_kind,
            0,
        );
        let limit_offset =
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, from_offset, byte_count);
        // Prepare the fast loop.
        let mut type_: MachineType = if from_one_byte { MachineType::Uint8() } else { MachineType::Uint16() };
        let mut rep: MachineRepresentation =
            if to_one_byte { MachineRepresentation::Word8 } else { MachineRepresentation::Word16 };
        let from_increment: i32 = 1i32.wrapping_shl(elements_kind_to_shift_size(from_kind) as u32);
        let mut to_increment: i32 = 1i32.wrapping_shl(elements_kind_to_shift_size(to_kind) as u32);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            current_to_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(to_offset, &raw mut (*this).base.base_code_assembler)
        );
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[current_to_offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        let mut to_index_constant: i32 = 0;
        let mut from_index_constant: i32 = 0;
        let mut index_same = from_encoding == to_encoding
            && (from_index.to_node_ptr() == to_index.to_node_ptr()
                || (CodeAssembler::try_to_int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node_int_ptr_t(from_index),
                    &raw mut from_index_constant,
                ) && CodeAssembler::try_to_int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node_int_ptr_t(to_index),
                    &raw mut to_index_constant,
                ) && from_index_constant == to_index_constant));
        {
            rt::temp!(t, function_91);
            function_91::construct::<CopyStringCharactersClosure<T>>(
                t.p(),
                CopyStringCharactersClosure::<T> {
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
            CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                IntPtrT,
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                this as *mut CodeStubAssembler,
                &raw const vars,
                from_offset,
                limit_offset,
                t.live(),
                from_increment,
                CodeStubAssembler::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
    }

    /// Torque wrapper methods for call_search_string_raw for each combination of
    /// search and subject character widths (char8/char16). This is a workaround
    /// for Torque's current lack of support for extern macros with generics.
    pub unsafe fn search_one_byte_string_in_two_byte_string(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::call_search_string_raw::<u16, u8>(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn search_one_byte_string_in_one_byte_string(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::call_search_string_raw::<u8, u8>(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn search_two_byte_string_in_two_byte_string(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::call_search_string_raw::<u16, u16>(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn search_two_byte_string_in_one_byte_string(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::call_search_string_raw::<u8, u16>(
            this,
            subject_ptr,
            subject_length,
            search_ptr,
            search_length,
            start_position,
        )
    }

    pub unsafe fn search_one_byte_in_one_byte_string(
        this: *mut Self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let subject_start_ptr =
            CodeAssembler::raw_ptr_add(&raw mut (*this).base.base_code_assembler, subject_ptr, start_position);
        let search_byte = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint8_t(CodeAssembler::load_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                search_ptr.to_node_ptr(),
            )),
        );
        let search_length = CodeAssembler::unsigned_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base_code_assembler,
                subject_length,
                start_position,
            )),
        );
        let memchr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::libc_memchr_function(),
        );
        let result_address = CodeAssembler::unchecked_cast::<RawPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function::<RawPtrT, IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_code_assembler,
                memchr.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Pointer()),
                make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), subject_start_ptr),
                make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), search_byte),
                make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), search_length),
            ),
        );
        {
            rt::temp!(t, function_2<TNode<IntPtrT>>);
            rt::temp!(t_2, function_2<TNode<IntPtrT>>);
            CodeStubAssembler::select::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
                this as *mut CodeStubAssembler,
                CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_raw_ptr_t(result_address),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                ),
                {
                    function_2::<TNode<IntPtrT>>::construct::<
                        StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2,
                    >(
                        t.p(), StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2 { this_: this }
                    );
                    t.live()
                },
                {
                    function_2::<TNode<IntPtrT>>::construct::<StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure>(
                        t_2.p(),
                        StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure {
                            this_: this,
                            result_address,
                            subject_start_ptr,
                            start_position,
                        },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2 {
    pub this_: *mut StringBuiltinsAssembler,
}

impl StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base_code_assembler, -1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure {
    pub this_: *mut StringBuiltinsAssembler,
    pub result_address: TNode<RawPtrT>,
    pub subject_start_ptr: TNode<RawPtrT>,
    pub start_position: TNode<IntPtrT>,
}

impl StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_add(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::raw_ptr_sub_raw_ptr_t(
                &raw mut (*(*this).this_).base.base_code_assembler,
                (*this).result_address,
                (*this).subject_start_ptr,
            ),
            (*this).start_position,
        )
    }
}

impl Call<TNode<IntPtrT>, 0> for StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<IntPtrT> {
        StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure_2::call(this)
    }
}

impl Call<TNode<IntPtrT>, 0> for StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<IntPtrT> {
        StringBuiltinsAssemblerSearchOneByteInOneByteStringClosure::call(this)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn generate_string_equal(
        this: *mut Self,
        left: TNode<String>,
        right: TNode<String>,
        length: TNode<IntPtrT>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_left = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(left, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_right = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(right, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_equal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notequal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_indirect = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            start = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, start);
        bind!(this, start);
        let lhs = TypedCodeAssemblerVariable::<String>::value(var_left);
        let rhs = TypedCodeAssemblerVariable::<String>::value(var_right);
        let lhs_instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(lhs),
        );
        let rhs_instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(rhs),
        );
        Self::string_equal_core(
            this,
            lhs,
            TNode::<Word32T>::from_t_node_uint16_t(lhs_instance_type),
            rhs,
            TNode::<Word32T>::from_t_node_uint16_t(rhs_instance_type),
            length,
            if_equal,
            if_notequal,
            if_indirect,
        );
        bind!(this, if_indirect);
        {
            rt::object!(
                restart = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                            as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Try to unwrap indirect strings, restart the above attempt on success.
            Self::maybe_deref_indirect_strings(
                this,
                var_left,
                TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
                var_right,
                TNode::<Int32T>::from_t_node_uint16_t(rhs_instance_type),
                restart,
            );
            CodeAssembler::tail_call_runtime::<String, String>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::StringEqual,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                    this as *mut CodeStubAssembler,
                )),
                lhs,
                rhs,
            );
            bind!(this, restart);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value(var_left)),
                    TNode::<UnionObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value(var_right)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2028_VALUE.p() }),
                )),
                if_equal,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, start);
        }
        bind!(this, if_equal);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, if_notequal);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    pub unsafe fn string_equal_core(
        this: *mut Self,
        lhs: TNode<String>,
        lhs_instance_type: TNode<Word32T>,
        rhs: TNode<String>,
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
        let both_instance_types = CodeAssembler::word32_or_word32_t(
            &raw mut (*this).base.base_code_assembler,
            lhs_instance_type,
            CodeAssembler::word32_shl_word32_t(
                &raw mut (*this).base.base_code_assembler,
                rhs_instance_type,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    8,
                )),
            ),
        );
        // Check if both {lhs} and {rhs} are internalized. Since we already know
        // that they're not the same object, they're not equal in that case.
        let both_internalized_mask = (IS_NOT_INTERNALIZED_MASK | (IS_NOT_INTERNALIZED_MASK << 8)) as i32;
        let both_internalized_tag = (kInternalizedTag | (kInternalizedTag << 8)) as i32;
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word32_and_word32_t_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    both_instance_types,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        both_internalized_mask,
                    )),
                ),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    both_internalized_tag,
                )),
            )),
            if_not_equal,
            GotoHint::None,
        );
        // Check if both {lhs} and {rhs} are direct strings, and that in case of
        // ExternalStrings the data pointer is cached.
        const { assert!(kUncachedExternalStringTag != 0) };
        let both_direct_string_mask = (IS_INDIRECT_STRING_MASK
            | UNCACHED_EXTERNAL_STRING_MASK
            | ((IS_INDIRECT_STRING_MASK | UNCACHED_EXTERNAL_STRING_MASK) << 8))
            as i32;
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word32_and_word32_t_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    both_instance_types,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        both_direct_string_mask,
                    )),
                ),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_indirect,
            GotoHint::None,
        );
        rt::object!(
            if_skip_fast_case = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast_case = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_oneonebytestring = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_twotwobytestring = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_onetwobytestring = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_twoonebytestring = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Dispatch based on the {lhs} and {rhs} string encoding.
        let both_string_encoding_mask = (STRING_ENCODING_MASK | (STRING_ENCODING_MASK << 8)) as i32;
        let both_external_string_tag = kExternalStringTag as i32 | ((kExternalStringTag as i32) << 8);
        let one_one_byte_string_tag = (kOneByteStringTag | (kOneByteStringTag << 8)) as i32;
        let two_two_byte_string_tag = (kTwoByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let one_two_byte_string_tag = (kOneByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let masked_instance_types = CodeAssembler::word32_and_word32_t_word32_t(
            &raw mut (*this).base.base_code_assembler,
            both_instance_types,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                both_string_encoding_mask,
            )),
        );
        let both_are_one_byte = TNode::<Word32T>::from_t_node(CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base_code_assembler,
            masked_instance_types,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                one_one_byte_string_tag,
            )),
        ));
        let both_are_two_byte = TNode::<Word32T>::from_t_node(CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base_code_assembler,
            masked_instance_types,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                two_two_byte_string_tag,
            )),
        ));
        // If both strings are not external we know that their payload length is
        // kTagged sized. When they have the same type we can compare in chunks. The
        // padding bytes are set to zero.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(CodeAssembler::word32_and_word32_t_word32_t(
                &raw mut (*this).base.base_code_assembler,
                both_instance_types,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    both_external_string_tag,
                )),
            )),
            if_skip_fast_case,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            byte_length = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(length, &raw mut (*this).base.base_code_assembler)
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(both_are_one_byte),
            if_fast_case,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            byte_length,
            CodeAssembler::word_shl(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(byte_length),
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    1,
                )),
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(both_are_two_byte),
            if_fast_case,
            if_skip_fast_case,
            BranchHint::None,
        );
        bind!(this, if_fast_case);
        Self::string_equal_fast_loop(
            this,
            lhs,
            lhs_instance_type,
            rhs,
            rhs_instance_type,
            TypedCodeAssemblerVariable::<IntPtrT>::value(byte_length),
            if_equal,
            if_not_equal,
        );
        bind!(this, if_skip_fast_case);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(both_are_one_byte),
            if_oneonebytestring,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(both_are_two_byte),
            if_twotwobytestring,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                masked_instance_types,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    one_two_byte_string_tag,
                )),
            )),
            if_onetwobytestring,
            if_twoonebytestring,
            BranchHint::None,
        );
        bind!(this, if_oneonebytestring);
        Self::string_equal_loop(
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
        bind!(this, if_twotwobytestring);
        Self::string_equal_loop(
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
        bind!(this, if_onetwobytestring);
        Self::string_equal_loop(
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
        bind!(this, if_twoonebytestring);
        Self::string_equal_loop(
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

    pub unsafe fn string_equal_fast_loop(
        this: *mut Self,
        lhs: TNode<String>,
        lhs_instance_type: TNode<Word32T>,
        rhs: TNode<String>,
        rhs_instance_type: TNode<Word32T>,
        byte_length: TNode<IntPtrT>,
        if_equal: *mut CodeAssemblerLabel,
        mut if_not_equal: *mut CodeAssemblerLabel,
    ) {
        let lhs_data = Self::direct_string_data(this, lhs, lhs_instance_type);
        let rhs_data = Self::direct_string_data(this, rhs, rhs_instance_type);
        let chunk = TAGGED_SIZE;
        // Round up the byte_length to `ceiling(length / kChunk) * kChunk`
        let rounded_up_len = CodeAssembler::unchecked_cast_t_node::<WordT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word_and_word_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::unchecked_cast_t_node::<IntPtrT, WordT>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        byte_length,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            (chunk - 1) as isize,
                        ),
                    ),
                ),
                CodeAssembler::unchecked_cast_t_node::<IntPtrT, WordT>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, !(chunk - 1) as isize),
                ),
            ),
        );
        let lhs_end = CodeAssembler::raw_ptr_add(&raw mut (*this).base.base_code_assembler, lhs_data, rounded_up_len);
        // Compare strings in chunks of either 4 or 8 bytes, depending on the
        // alignment of allocations.
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            rhs_ptr = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(rhs_data, &raw mut (*this).base.base_code_assembler)
        );
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[rhs_ptr as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        if chunk == element_size_in_bytes(MachineRepresentation::Word64) {
            {
                rt::temp!(t, function_100);
                function_100::construct::<StringBuiltinsAssemblerStringEqualFastLoopClosure>(
                    t.p(),
                    StringBuiltinsAssemblerStringEqualFastLoopClosure {
                        this_: this,
                        rhs_ptr,
                        if_not_equal: &raw mut if_not_equal,
                    },
                );
                CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                    RawPtrT,
                    { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    lhs_data,
                    lhs_end,
                    t.live(),
                    chunk,
                    CodeStubAssembler::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
        } else {
            {
                rt::temp!(t, function_100);
                function_100::construct::<StringBuiltinsAssemblerStringEqualFastLoopClosure_2>(
                    t.p(),
                    StringBuiltinsAssemblerStringEqualFastLoopClosure_2 {
                        this_: this,
                        rhs_ptr,
                        if_not_equal: &raw mut if_not_equal,
                    },
                );
                CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                    RawPtrT,
                    { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    lhs_data,
                    lhs_end,
                    t.live(),
                    chunk,
                    CodeStubAssembler::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_equal);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerStringEqualFastLoopClosure {
    pub this_: *mut StringBuiltinsAssembler,
    pub rhs_ptr: *mut TypedCodeAssemblerVariable<RawPtrT>,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssemblerStringEqualFastLoopClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        let lhs_value = TNode::<Word64T>::from_t_node_uint64_t(CodeAssembler::load_uint64_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            lhs_ptr.to_node_ptr(),
        ));
        let rhs_value = TNode::<Word64T>::from_t_node_uint64_t(CodeAssembler::load_uint64_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TypedCodeAssemblerVariable::<RawPtrT>::value((*this).rhs_ptr).to_node_ptr(),
        ));
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word64_not_equal(
                &raw mut (*(*this).this_).base.base_code_assembler,
                lhs_value,
                rhs_value,
            )),
            *(*this).if_not_equal,
            GotoHint::None,
        );
        // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
        // advanced along loop's {var_index}.
        CodeStubAssembler::increment::<RawPtrT>((*this).this_ as *mut CodeStubAssembler, (*this).rhs_ptr, 4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerStringEqualFastLoopClosure_2 {
    pub this_: *mut StringBuiltinsAssembler,
    pub rhs_ptr: *mut TypedCodeAssemblerVariable<RawPtrT>,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringBuiltinsAssemblerStringEqualFastLoopClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        let lhs_value = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::load_uint32_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            lhs_ptr.to_node_ptr(),
        ));
        let rhs_value = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::load_uint32_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TypedCodeAssemblerVariable::<RawPtrT>::value((*this).rhs_ptr).to_node_ptr(),
        ));
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*(*this).this_).base.base_code_assembler,
                lhs_value,
                rhs_value,
            )),
            *(*this).if_not_equal,
            GotoHint::None,
        );
        // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
        // advanced along loop's {var_index}.
        CodeStubAssembler::increment::<RawPtrT>((*this).this_ as *mut CodeStubAssembler, (*this).rhs_ptr, 4);
    }
}

impl builtins_array_gen::Call<TNode<RawPtrT>, ()> for StringBuiltinsAssemblerStringEqualFastLoopClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        StringBuiltinsAssemblerStringEqualFastLoopClosure::call(this, lhs_ptr)
    }
}

impl builtins_array_gen::Call<TNode<RawPtrT>, ()> for StringBuiltinsAssemblerStringEqualFastLoopClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        StringBuiltinsAssemblerStringEqualFastLoopClosure_2::call(this, lhs_ptr)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn string_equal_loop(
        this: *mut Self,
        lhs: TNode<String>,
        lhs_instance_type: TNode<Word32T>,
        mut lhs_type: MachineType,
        rhs: TNode<String>,
        rhs_instance_type: TNode<Word32T>,
        mut rhs_type: MachineType,
        length: TNode<IntPtrT>,
        if_equal: *mut CodeAssemblerLabel,
        mut if_not_equal: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StringEqual_Loop".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1970_VALUE.p() }),
            ),
        );
        // Compute the effective offset of the first character.
        let lhs_data = Self::direct_string_data(this, lhs, lhs_instance_type);
        let rhs_data = Self::direct_string_data(this, rhs, rhs_instance_type);
        let lhs_end = CodeAssembler::raw_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            lhs_data,
            CodeAssembler::word_shl(
                &raw mut (*this).base.base_code_assembler,
                length,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    element_size_log2_of(lhs_type.representation()) as isize,
                )),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            rhs_ptr = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(rhs_data, &raw mut (*this).base.base_code_assembler)
        );
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[rhs_ptr as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        {
            rt::temp!(t, function_100);
            function_100::construct::<StringEqualLoopClosure>(
                t.p(),
                StringEqualLoopClosure {
                    this_: this,
                    lhs_type: &raw mut lhs_type,
                    rhs_type: &raw mut rhs_type,
                    rhs_ptr,
                    if_not_equal: &raw mut if_not_equal,
                },
            );
            CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                RawPtrT,
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(
                this as *mut CodeStubAssembler,
                &raw const vars,
                lhs_data,
                lhs_end,
                t.live(),
                element_size_in_bytes(lhs_type.representation()),
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        // All characters are checked and no difference was found, so the strings
        // are equal.
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_equal);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEqualLoopClosure {
    pub this_: *mut StringBuiltinsAssembler,
    pub lhs_type: *mut MachineType,
    pub rhs_type: *mut MachineType,
    pub rhs_ptr: *mut TypedCodeAssemblerVariable<RawPtrT>,
    pub if_not_equal: *mut *mut CodeAssemblerLabel,
}

impl StringEqualLoopClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) {
        let lhs_value = CodeAssembler::unchecked_cast::<Word32T>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::load_machine_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                *(*this).lhs_type,
                lhs_ptr.to_node_ptr(),
            ),
        );
        let rhs_value = CodeAssembler::unchecked_cast::<Word32T>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::load_machine_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                *(*this).rhs_type,
                TypedCodeAssemblerVariable::<RawPtrT>::value((*this).rhs_ptr).to_node_ptr(),
            ),
        );
        // Check if the characters match.
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*(*this).this_).base.base_code_assembler,
                lhs_value,
                rhs_value,
            )),
            *(*this).if_not_equal,
            GotoHint::None,
        );
        // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
        // advanced along loop's {var_index}.
        CodeStubAssembler::increment::<RawPtrT>(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).rhs_ptr,
            element_size_in_bytes((*(*this).rhs_type).representation()),
        );
    }
}

impl builtins_array_gen::Call<TNode<RawPtrT>, ()> for StringEqualLoopClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs_ptr: TNode<RawPtrT>) { StringEqualLoopClosure::call(this, lhs_ptr) }
}

impl StringBuiltinsAssembler {
    pub unsafe fn string_from_single_utf16_encoded_code_point(
        this: *mut Self,
        codepoint: TNode<Int32T>,
    ) -> TNode<String> {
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
            if_isword16 = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_isword32 = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(codepoint),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0x10000,
                )),
            )),
            if_isword16,
            if_isword32,
            BranchHint::None,
        );
        bind!(this, if_isword16);
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            CodeStubAssembler::string_from_single_char_code_uint16_t(
                this as *mut CodeStubAssembler,
                CodeAssembler::unchecked_cast_t_node::<Int32T, Uint16T>(
                    &raw mut (*this).base.base_code_assembler,
                    codepoint,
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        bind!(this, if_isword32);
        let value = CodeStubAssembler::allocate_seq_two_byte_string(
            this as *mut CodeStubAssembler,
            2,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineRepresentation::Word32,
            value.to_node_ptr(),
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            )
            .to_node_ptr(),
            codepoint.to_node_ptr(),
        );
        TypedCodeAssemblerVariable::<String>::assign(var_result, value);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        bind!(this, return_result);
        TypedCodeAssemblerVariable::<String>::value(var_result)
    }

    pub unsafe fn allocate_cons_string(
        this: *mut Self,
        length: TNode<Uint32T>,
        left: TNode<String>,
        right: TNode<String>,
    ) -> TNode<String> {
        // Added string can be a cons string.
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Allocating ConsString".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1434_VALUE.p() }),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            first = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(left, &raw mut (*this).base.base_code_assembler)
        );
        let left_instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(left),
        ));
        rt::object!(
            handle_right = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_int32_t(left_instance_type),
                THIN_STRING_TAG_BIT,
            )),
            handle_right,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<String>::assign(
            first,
            CodeStubAssembler::load_object_field_string(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(left),
                offset_of!(ThinString, actual) as i32,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, handle_right);
        bind!(this, handle_right);
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            second = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(right, &raw mut (*this).base.base_code_assembler)
        );
        let right_instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(right),
        ));
        rt::object!(
            allocate = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_int32_t(right_instance_type),
                THIN_STRING_TAG_BIT,
            )),
            allocate,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<String>::assign(
            second,
            CodeStubAssembler::load_object_field_string(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(right),
                offset_of!(ThinString, actual) as i32,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate);
        bind!(this, allocate);
        // Determine the resulting ConsString map to use depending on whether
        // any of {left} or {right} has two byte encoding.
        const { assert!(kOneByteStringTag != 0) };
        const { assert!(kTwoByteStringTag == 0) };
        let combined_instance_type = CodeAssembler::word32_and(
            &raw mut (*this).base.base_code_assembler,
            left_instance_type,
            right_instance_type,
        );
        let result_map: TNode<Map> = {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(combined_instance_type),
                        STRING_ENCODING_MASK,
                    ),
                    {
                        function_2::<TNode<Object>>::construct::<AllocateConsStringClosure>(
                            t.p(),
                            AllocateConsStringClosure { this_: this },
                        );
                        t.live()
                    },
                    {
                        function_2::<TNode<Object>>::construct::<AllocateConsStringClosure_2>(
                            t_2.p(),
                            AllocateConsStringClosure_2 { this_: this },
                        );
                        t_2.live()
                    },
                    BranchHint::None,
                ),
                rt::EMPTY.as_ptr(),
            ))
        };
        let result = CodeStubAssembler::allocate_in_new_space_i32(
            this as *mut CodeStubAssembler,
            size_of::<ConsString>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(this as *mut CodeStubAssembler, result, result_map);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Uint32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, base.length) as i32,
            length,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, base.base.raw_hash_field) as i32,
            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, Name::EMPTY_HASH_FIELD),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<String, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, first) as i32,
            TypedCodeAssemblerVariable::<String>::value(first),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<String, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            result,
            offset_of!(ConsString, second) as i32,
            TypedCodeAssemblerVariable::<String>::value(second),
        );
        <CodeAssemblerCheckedNode<HeapObject, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            result,
            rt::EMPTY.as_ptr(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateConsStringClosure {
    pub this_: *mut StringBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateConsStringClosure_2 {
    pub this_: *mut StringBuiltinsAssembler,
}

impl AllocateConsStringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Map>> {
        CodeStubAssembler::cons_one_byte_string_map_constant((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AllocateConsStringClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Map>> {
        CodeStubAssembler::cons_two_byte_string_map_constant((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Call<TNode<ReadOnly<Map>>, 0> for AllocateConsStringClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<Map>> { AllocateConsStringClosure::call(this) }
}

impl Call<TNode<ReadOnly<Map>>, 0> for AllocateConsStringClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<Map>> { AllocateConsStringClosure_2::call(this) }
}

impl StringBuiltinsAssembler {
    pub unsafe fn string_add(
        this: *mut Self,
        context: TNodeSmiContext,
        left: TNode<String>,
        right: TNode<String>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            result = TypedCodeAssemblerVariable::<String>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            check_right = CodeAssemblerLabel::construct(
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
            cons = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                result as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let left_length = CodeStubAssembler::load_string_length_as_word32(this as *mut CodeStubAssembler, left);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(left_length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            check_right,
            GotoHint::Label,
        );
        TypedCodeAssemblerVariable::<String>::assign(result, right);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, check_right);
        let right_length = CodeStubAssembler::load_string_length_as_word32(this as *mut CodeStubAssembler, right);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(right_length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            cons,
            GotoHint::Label,
        );
        TypedCodeAssemblerVariable::<String>::assign(result, left);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, cons);
        {
            let new_length =
                CodeAssembler::uint32_add(&raw mut (*this).base.base_code_assembler, left_length, right_length);
            // If new length is greater than String::MAX_LENGTH, goto runtime to
            // throw. Note: we also need to invalidate the string length protector, so
            // can't just throw here directly.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(new_length),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        String::MAX_LENGTH,
                    )),
                )),
                runtime,
                GotoHint::Fallthrough,
            );
            rt::object!(
                TypedCodeAssemblerVariable<String>,
                var_left = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
                >(left, &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<String>,
                var_right = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
                >(right, &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                non_cons = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                            as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                slow = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(new_length),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ConsString::MIN_LENGTH,
                    )),
                )),
                non_cons,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<String>::assign(
                result,
                Self::allocate_cons_string(
                    this,
                    new_length,
                    TypedCodeAssemblerVariable::<String>::value(var_left),
                    TypedCodeAssemblerVariable::<String>::value(var_right),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, non_cons);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"Full string concatenate".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1489_VALUE.p() }),
                ),
            );
            let left_instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value(var_left)),
            ));
            let right_instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value(var_right)),
            ));
            // Check if both strings are sequential.
            const { assert!(kSeqStringTag as i32 == 0) };
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_or(
                        &raw mut (*this).base.base_code_assembler,
                        left_instance_type,
                        right_instance_type,
                    )),
                    STRING_REPRESENTATION_MASK,
                )),
                slow,
                GotoHint::None,
            );
            let word_left_length = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(left_length),
                )),
            );
            let word_right_length = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(right_length),
                )),
            );
            // Allocating the result string below may trigger a GC that internalizes
            // {var_left} or {var_right} in place, turning a sequential string into a
            // ThinString. The copies below read them with their (now stale) sequential
            // layout, so re-check after the allocation and fall back to the runtime
            // (which handles any representation) if either transitioned. {result} is
            // only committed once the check passes, so the bailout leaves it unbound
            // like the other paths to {runtime}.
            let bail_if_not_sequential = StringAddClosure { this_: this, var_left, runtime, var_right };
            rt::object!(
                two_byte = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            const { assert!(kTwoByteStringTag == 0) };
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_not_set_word32(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                        &raw mut (*this).base.base_code_assembler,
                        left_instance_type,
                        right_instance_type,
                    )),
                    STRING_ENCODING_MASK,
                )),
                two_byte,
                GotoHint::None,
            );
            // One-byte sequential string case
            let one_byte_result = TNode::<String>::from_t_node_seq_one_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    new_length,
                ),
            );
            StringAddClosure::call(&raw const bail_if_not_sequential);
            TypedCodeAssemblerVariable::<String>::assign(result, one_byte_result);
            Self::copy_string_characters::<String>(
                this,
                TypedCodeAssemblerVariable::<String>::value(var_left),
                TypedCodeAssemblerVariable::<String>::value(result),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                word_left_length,
                StringEncoding::ONE_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            Self::copy_string_characters::<String>(
                this,
                TypedCodeAssemblerVariable::<String>::value(var_right),
                TypedCodeAssemblerVariable::<String>::value(result),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                word_left_length,
                word_right_length,
                StringEncoding::ONE_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, two_byte);
            {
                // Two-byte sequential string case
                let two_byte_result = TNode::<String>::from_t_node_seq_two_byte_string(
                    TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        new_length,
                    ),
                );
                StringAddClosure::call(&raw const bail_if_not_sequential);
                TypedCodeAssemblerVariable::<String>::assign(result, two_byte_result);
                rt::object!(
                    left_two_byte = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    right_two_byte = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_not_set_word32(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(left_instance_type),
                        STRING_ENCODING_MASK,
                    )),
                    left_two_byte,
                    GotoHint::None,
                );
                // Left is one-byte (right must be two-byte).
                Self::copy_string_characters::<String>(
                    this,
                    TypedCodeAssemblerVariable::<String>::value(var_left),
                    TypedCodeAssemblerVariable::<String>::value(result),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    word_left_length,
                    StringEncoding::ONE_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, right_two_byte);
                bind!(this, left_two_byte);
                // Left is two-byte, right is unknown.
                Self::copy_string_characters::<String>(
                    this,
                    TypedCodeAssemblerVariable::<String>::value(var_left),
                    TypedCodeAssemblerVariable::<String>::value(result),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    word_left_length,
                    StringEncoding::TWO_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_not_set_word32(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(right_instance_type),
                        STRING_ENCODING_MASK,
                    )),
                    right_two_byte,
                    GotoHint::None,
                );
                // Left was two-byte, right is one-byte.
                Self::copy_string_characters::<String>(
                    this,
                    TypedCodeAssemblerVariable::<String>::value(var_right),
                    TypedCodeAssemblerVariable::<String>::value(result),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    word_left_length,
                    word_right_length,
                    StringEncoding::ONE_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, right_two_byte);
                Self::copy_string_characters::<String>(
                    this,
                    TypedCodeAssemblerVariable::<String>::value(var_right),
                    TypedCodeAssemblerVariable::<String>::value(result),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    word_left_length,
                    word_right_length,
                    StringEncoding::TWO_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            }
            bind!(this, slow);
            // Try to unwrap indirect strings, restart the above attempt on success.
            Self::maybe_deref_indirect_strings(
                this,
                var_left,
                left_instance_type,
                var_right,
                right_instance_type,
                non_cons,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, runtime);
        }
        bind!(this, runtime);
        TypedCodeAssemblerVariable::<String>::assign(
            result,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_function_id::<String, String, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringAdd,
                    TNode::<Object>::from_t_node_smi_union_object(context),
                    left,
                    right,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        TypedCodeAssemblerVariable::<String>::value(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddClosure {
    pub this_: *mut StringBuiltinsAssembler,
    pub var_left: *mut TypedCodeAssemblerVariable<String>,
    pub runtime: *mut CodeAssemblerLabel,
    pub var_right: *mut TypedCodeAssemblerVariable<String>,
}

impl StringAddClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_sequential_string(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value((*this).var_left)),
            )),
            (*this).runtime,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_sequential_string(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value((*this).var_right)),
            )),
            (*this).runtime,
            GotoHint::None,
        );
    }
}

impl StringBuiltinsAssembler {
    /// Check if |string| is an indirect (thin or flat cons) string type that can
    /// be dereferenced by deref_indirect_string.
    pub unsafe fn branch_if_can_deref_indirect_string(
        this: *mut Self,
        string: TNode<String>,
        instance_type: TNode<Int32T>,
        can_deref: *mut CodeAssemblerLabel,
        cannot_deref: *mut CodeAssemblerLabel,
    ) {
        let representation = CodeAssembler::word32_and(
            &raw mut (*this).base.base_code_assembler,
            instance_type,
            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, STRING_REPRESENTATION_MASK as i32),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(representation),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    kThinStringTag as i32,
                )),
            )),
            can_deref,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(representation),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    kConsStringTag as i32,
                )),
            )),
            cannot_deref,
            GotoHint::None,
        );
        // Cons string.
        let rhs = CodeStubAssembler::load_object_field_string(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(string),
            offset_of!(ConsString, second) as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_string(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_string(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_878_VALUE.p() }),
            )),
            can_deref,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, cannot_deref);
    }

    /// Allocate an appropriate one- or two-byte ConsString with the first and
    /// second parts specified by |left| and |right|.
    /// Unpack an indirect (thin or flat cons) string type.
    pub unsafe fn deref_indirect_string(
        this: *mut Self,
        var_string: *mut TypedCodeAssemblerVariable<String>,
        instance_type: TNode<Int32T>,
    ) {
        const { assert!(offset_of!(ThinString, actual) as i32 == offset_of!(ConsString, first) as i32) };
        TypedCodeAssemblerVariable::<String>::assign(
            var_string,
            CodeStubAssembler::load_object_field_string(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value(var_string)),
                offset_of!(ThinString, actual) as i32,
            ),
        );
    }

    /// Check if |var_string| has an indirect (thin or flat cons) string type, and
    /// unpack it if so.
    pub unsafe fn maybe_deref_indirect_string(
        this: *mut Self,
        var_string: *mut TypedCodeAssemblerVariable<String>,
        instance_type: TNode<Int32T>,
        did_deref: *mut CodeAssemblerLabel,
        cannot_deref: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            deref = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::branch_if_can_deref_indirect_string(
            this,
            TypedCodeAssemblerVariable::<String>::value(var_string),
            instance_type,
            deref,
            cannot_deref,
        );
        bind!(this, deref);
        Self::deref_indirect_string(this, var_string, instance_type);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, did_deref);
    }

    /// Check if |var_left| or |var_right| has an indirect (thin or flat cons)
    /// string type, and unpack it/them if so. Fall through if nothing was done.
    pub unsafe fn maybe_deref_indirect_strings(
        this: *mut Self,
        var_left: *mut TypedCodeAssemblerVariable<String>,
        left_instance_type: TNode<Int32T>,
        var_right: *mut TypedCodeAssemblerVariable<String>,
        right_instance_type: TNode<Int32T>,
        did_something: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            did_nothing_left = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            did_something_left = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            didnt_do_anything = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::maybe_deref_indirect_string(this, var_left, left_instance_type, did_something_left, did_nothing_left);
        bind!(this, did_something_left);
        Self::maybe_deref_indirect_string(this, var_right, right_instance_type, did_something, did_something);
        bind!(this, did_nothing_left);
        Self::maybe_deref_indirect_string(this, var_right, right_instance_type, did_something, didnt_do_anything);
        bind!(this, didnt_do_anything);
        // Fall through if neither string was an indirect string.
    }

    pub unsafe fn deref_indirect_string_t_node(
        this: *mut Self,
        string: TNode<String>,
        instance_type: TNode<Int32T>,
        cannot_deref: *mut CodeAssemblerLabel,
    ) -> TNode<String> {
        rt::object!(
            deref = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::branch_if_can_deref_indirect_string(this, string, instance_type, deref, cannot_deref);
        bind!(this, deref);
        const { assert!(offset_of!(ThinString, actual) as i32 == offset_of!(ConsString, first) as i32) };
        CodeStubAssembler::load_object_field_string(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(string),
            offset_of!(ThinString, actual) as i32,
        )
    }
}

impl Generate {
    pub unsafe fn StringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringAddNoMapCheckAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringAdd_NoMapCheck".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            711,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringAdd_NoMapCheck);
        StringAddNoMapCheckAssembler::generate_string_add_no_map_check_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddNoMapCheckAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringAddNoMapCheckAssembler {
    pub unsafe fn generate_string_add_no_map_check_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_16::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_775_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_16::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_873_VALUE.p() }),
        );
        let context = Self::unchecked_parameter(this, ArrayIncludesHoleyDoublesDescriptorParameterIndices_16::Context);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(StringBuiltinsAssembler::string_add(
                this as *mut StringBuiltinsAssembler,
                context,
                left,
                right,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_16,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_16,
    ) -> TNodeSmiContext {
        CodeAssembler::unchecked_parameter::<Union<Smi, Context>>(
            &raw mut (*this).base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for StringAddNoMapCheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringAddNoMapCheckAssembler) { StringAddNoMapCheckAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn SubString(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubStringAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SubString".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            720,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::SubString);
        SubStringAssembler::generate_sub_string_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringAssembler {
    pub base: StringBuiltinsAssembler,
}

impl SubStringAssembler {
    pub unsafe fn generate_sub_string_impl(this: *mut Self) {
        let string = Self::parameter::<String>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_31::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_946_VALUE.p() }),
        );
        let from = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_31::From,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_208_VALUE.p() }),
        );
        let to = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_31::To,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1622_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(StringBuiltinsAssembler::sub_string_int_ptr_t(
                this as *mut StringBuiltinsAssembler,
                string,
                CodeStubAssembler::smi_untag(&raw mut (*this).base.base, from),
                CodeStubAssembler::smi_untag(&raw mut (*this).base.base, to),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_31,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for SubStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubStringAssembler) { SubStringAssembler::destroy(this) }
}

impl StringBuiltinsAssembler {
    pub unsafe fn generate_seq_string_relational_comparison_seq_one_byte_string(
        this: *mut Self,
        lhs: TNode<String>,
        rhs: TNode<String>,
        if_less: *mut CodeAssemblerLabel,
        if_equal: *mut CodeAssemblerLabel,
        if_greater: *mut CodeAssemblerLabel,
    ) {
        let lhs_length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, lhs);
        let rhs_length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, rhs);
        let length = CodeStubAssembler::int_ptr_min(this as *mut CodeStubAssembler, lhs_length, rhs_length);
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        let begin_offset: i32 = 11;
        let begin = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, begin_offset as isize);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(begin, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            chunk_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_offset as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            char_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_offset as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let char_size: i32 = 1;
        let end = CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, begin, length);
        // Unrolled first iteration.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_done,
            GotoHint::None,
        );
        let chunk_size = TAGGED_SIZE;
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(lhs_chunk),
                    TNode::<Word32T>::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_offset,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG).wrapping_add(chunk_size)
                    as isize,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, chunk_loop);
        // Try skipping over chunks of CHUNK_SIZE identical characters.
        // This depends on padding (between strings' lengths and the actual end
        // of the heap object) being zeroed out.
        bind!(this, chunk_loop);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                TNode::<WordT>::from_t_node_int_ptr_t(end),
            )),
            if_done,
            GotoHint::None,
        );
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(lhs_chunk),
                    TNode::<Word32T>::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, chunk_size as isize),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, chunk_loop);
        bind!(this, char_loop);
        {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                    TNode::<WordT>::from_t_node_int_ptr_t(end),
                )),
                if_done,
                GotoHint::None,
            );
            let lhs_char = CodeAssembler::load_with_offset_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_char = CodeAssembler::load_with_offset_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            rt::object!(
                if_charsdiffer = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint8_t(lhs_char),
                    TNode::<Word32T>::from_t_node_uint8_t(rhs_char),
                )),
                if_charsdiffer,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_offset,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, char_size as isize),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, char_loop);
            bind!(this, if_charsdiffer);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint8_t(lhs_char),
                    TNode::<Word32T>::from_t_node_uint8_t(rhs_char),
                )),
                if_less,
                if_greater,
                BranchHint::None,
            );
        }
        bind!(this, if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lhs_length),
                TNode::<WordT>::from_t_node_int_ptr_t(rhs_length),
            )),
            if_equal,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lhs_length),
                TNode::<WordT>::from_t_node_int_ptr_t(rhs_length),
            )),
            if_less,
            if_greater,
            BranchHint::None,
        );
    }

    pub unsafe fn generate_seq_string_relational_comparison_seq_two_byte_string(
        this: *mut Self,
        lhs: TNode<String>,
        rhs: TNode<String>,
        if_less: *mut CodeAssemblerLabel,
        if_equal: *mut CodeAssemblerLabel,
        if_greater: *mut CodeAssemblerLabel,
    ) {
        let lhs_length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, lhs);
        let rhs_length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, rhs);
        let length = CodeStubAssembler::int_ptr_min(this as *mut CodeStubAssembler, lhs_length, rhs_length);
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        let begin_offset: i32 = 11;
        let begin = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, begin_offset as isize);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(begin, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            chunk_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_offset as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            char_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_offset as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let char_size: i32 = 2;
        let end = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            begin,
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, length, length),
        );
        // Unrolled first iteration.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_done,
            GotoHint::None,
        );
        let chunk_size = TAGGED_SIZE;
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(lhs_chunk),
                    TNode::<Word32T>::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_offset,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG).wrapping_add(chunk_size)
                    as isize,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, chunk_loop);
        // Try skipping over chunks of CHUNK_SIZE identical characters.
        // This depends on padding (between strings' lengths and the actual end
        // of the heap object) being zeroed out.
        bind!(this, chunk_loop);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                TNode::<WordT>::from_t_node_int_ptr_t(end),
            )),
            if_done,
            GotoHint::None,
        );
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(lhs_chunk),
                    TNode::<Word32T>::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset_uint64_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, chunk_size as isize),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, chunk_loop);
        bind!(this, char_loop);
        {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
                    TNode::<WordT>::from_t_node_int_ptr_t(end),
                )),
                if_done,
                GotoHint::None,
            );
            let lhs_char = CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            let rhs_char = CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset)),
            );
            rt::object!(
                if_charsdiffer = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint16_t(lhs_char),
                    TNode::<Word32T>::from_t_node_uint16_t(rhs_char),
                )),
                if_charsdiffer,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_offset,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, char_size as isize),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, char_loop);
            bind!(this, if_charsdiffer);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint16_t(lhs_char),
                    TNode::<Word32T>::from_t_node_uint16_t(rhs_char),
                )),
                if_less,
                if_greater,
                BranchHint::None,
            );
        }
        bind!(this, if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lhs_length),
                TNode::<WordT>::from_t_node_int_ptr_t(rhs_length),
            )),
            if_equal,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(lhs_length),
                TNode::<WordT>::from_t_node_int_ptr_t(rhs_length),
            )),
            if_less,
            if_greater,
            BranchHint::None,
        );
    }

    pub unsafe fn generate_string_relational_comparison(
        this: *mut Self,
        left: TNode<String>,
        right: TNode<String>,
        op: StringBuiltinsAssemblerStringComparison,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_left = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(left, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_right = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(right, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_less = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_equal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_greater = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            restart = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_left as *mut CodeAssemblerVariable, var_right as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, restart);
        bind!(this, restart);
        let lhs = TypedCodeAssemblerVariable::<String>::value(var_left);
        let rhs = TypedCodeAssemblerVariable::<String>::value(var_right);
        // Fast check to see if {lhs} and {rhs} refer to the same String object.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_string(lhs),
                TNode::<UnionObject>::from_t_node_string(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1924_VALUE.p() }),
            )),
            if_equal,
            GotoHint::None,
        );
        // Load instance types of {lhs} and {rhs}.
        let lhs_instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(lhs),
        );
        let rhs_instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(rhs),
        );
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = CodeAssembler::word32_or(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
            CodeAssembler::word32_shl(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Int32T>::from_t_node_uint16_t(rhs_instance_type),
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 8),
            ),
        );
        // Check that both {lhs} and {rhs} are flat one-byte strings.
        let both_string_representation_and_encoding_mask =
            (STRING_REPRESENTATION_AND_ENCODING_MASK | (STRING_REPRESENTATION_AND_ENCODING_MASK << 8)) as i32;
        let both_seq_one_byte_string_tag = (SEQ_ONE_BYTE_STRING_TAG | (SEQ_ONE_BYTE_STRING_TAG << 8)) as i32;
        let both_seq_two_byte_string_tag = (SEQ_TWO_BYTE_STRING_TAG | (SEQ_TWO_BYTE_STRING_TAG << 8)) as i32;
        rt::object!(
            if_bothonebyteseqstrings = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bothtwobytesseqstrings = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notbothseqstrings = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let both_string_tags = CodeAssembler::word32_and(
            &raw mut (*this).base.base_code_assembler,
            both_instance_types,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                both_string_representation_and_encoding_mask,
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(both_string_tags),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    both_seq_one_byte_string_tag,
                )),
            )),
            if_bothonebyteseqstrings,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(both_string_tags),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    both_seq_two_byte_string_tag,
                )),
            )),
            if_bothtwobytesseqstrings,
            if_notbothseqstrings,
            BranchHint::None,
        );
        bind!(this, if_bothonebyteseqstrings);
        Self::generate_seq_string_relational_comparison_seq_one_byte_string(
            this, lhs, rhs, if_less, if_equal, if_greater,
        );
        bind!(this, if_bothtwobytesseqstrings);
        Self::generate_seq_string_relational_comparison_seq_two_byte_string(
            this, lhs, rhs, if_less, if_equal, if_greater,
        );
        bind!(this, if_notbothseqstrings);
        // Try to unwrap indirect strings, restart the above attempt on success.
        Self::maybe_deref_indirect_strings(
            this,
            var_left,
            TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
            var_right,
            TNode::<Int32T>::from_t_node_uint16_t(rhs_instance_type),
            restart,
        );
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan => {
                CodeAssembler::tail_call_runtime::<String, String>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringLessThan,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::LessThanOrEqual => {
                CodeAssembler::tail_call_runtime::<String, String>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringLessThanOrEqual,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::GreaterThan => {
                CodeAssembler::tail_call_runtime::<String, String>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringGreaterThan,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                CodeAssembler::tail_call_runtime::<String, String>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringGreaterThanOrEqual,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                CodeAssembler::tail_call_runtime::<String, String>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringCompare,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    lhs,
                    rhs,
                );
            }
        }
        bind!(this, if_less);
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan
            | StringBuiltinsAssemblerStringComparison::LessThanOrEqual => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            StringBuiltinsAssemblerStringComparison::GreaterThan
            | StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base_code_assembler,
                        -1,
                    )),
                );
            }
        }
        bind!(this, if_equal);
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan
            | StringBuiltinsAssemblerStringComparison::GreaterThan => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            StringBuiltinsAssemblerStringComparison::LessThanOrEqual
            | StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                );
            }
        }
        bind!(this, if_greater);
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan
            | StringBuiltinsAssemblerStringComparison::LessThanOrEqual => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            StringBuiltinsAssemblerStringComparison::GreaterThan
            | StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                CodeAssembler::return_(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base_code_assembler,
                        1,
                    )),
                );
            }
        }
    }
}

impl Generate {
    pub unsafe fn StringEqual(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringEqualAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            961,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringEqual);
        StringEqualAssembler::generate_string_equal_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringEqualAssembler {
    pub unsafe fn generate_string_equal_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            StringEqualDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_565_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            StringEqualDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1405_VALUE.p() }),
        );
        let length = Self::unchecked_parameter(this, StringEqualDescriptorParameterIndices::Length);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        StringBuiltinsAssembler::generate_string_equal(this as *mut StringBuiltinsAssembler, left, right, length);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringEqualDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: StringEqualDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StringEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringEqualAssembler) { StringEqualAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StringLessThan(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringLessThanAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringLessThan".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            971,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringLessThan);
        StringLessThanAssembler::generate_string_less_than_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLessThanAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringLessThanAssembler {
    pub unsafe fn generate_string_less_than_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_496_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_198_VALUE.p() }),
        );
        StringBuiltinsAssembler::generate_string_relational_comparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            StringBuiltinsAssemblerStringComparison::LessThan,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StringLessThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringLessThanAssembler) { StringLessThanAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StringLessThanOrEqual(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringLessThanOrEqualAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringLessThanOrEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            977,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringLessThanOrEqual);
        StringLessThanOrEqualAssembler::generate_string_less_than_or_equal_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLessThanOrEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringLessThanOrEqualAssembler {
    pub unsafe fn generate_string_less_than_or_equal_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1057_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_901_VALUE.p() }),
        );
        StringBuiltinsAssembler::generate_string_relational_comparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            StringBuiltinsAssemblerStringComparison::LessThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StringLessThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringLessThanOrEqualAssembler) { StringLessThanOrEqualAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StringGreaterThan(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringGreaterThanAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringGreaterThan".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            984,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringGreaterThan);
        StringGreaterThanAssembler::generate_string_greater_than_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGreaterThanAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringGreaterThanAssembler {
    pub unsafe fn generate_string_greater_than_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1658_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_511_VALUE.p() }),
        );
        StringBuiltinsAssembler::generate_string_relational_comparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            StringBuiltinsAssemblerStringComparison::GreaterThan,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StringGreaterThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringGreaterThanAssembler) { StringGreaterThanAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StringCompare(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringCompareAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringCompare".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            991,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringCompare);
        StringCompareAssembler::generate_string_compare_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCompareAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringCompareAssembler {
    pub unsafe fn generate_string_compare_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1682_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1955_VALUE.p() }),
        );
        StringBuiltinsAssembler::generate_string_relational_comparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            StringBuiltinsAssemblerStringComparison::Compare,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StringCompareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringCompareAssembler) { StringCompareAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StringGreaterThanOrEqual(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringGreaterThanOrEqualAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringGreaterThanOrEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            997,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringGreaterThanOrEqual);
        StringGreaterThanOrEqualAssembler::generate_string_greater_than_or_equal_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGreaterThanOrEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringGreaterThanOrEqualAssembler {
    pub unsafe fn generate_string_greater_than_or_equal_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1601_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1573_VALUE.p() }),
        );
        StringBuiltinsAssembler::generate_string_relational_comparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StringGreaterThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringGreaterThanOrEqualAssembler) { StringGreaterThanOrEqualAssembler::destroy(this) }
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
        rt::object!(assembler = WasmJSStringEqualAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmJSStringEqual".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1010,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmJSStringEqual);
        WasmJSStringEqualAssembler::generate_wasm_js_string_equal_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSStringEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

impl WasmJSStringEqualAssembler {
    pub unsafe fn generate_wasm_js_string_equal_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            StringEqualDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_816_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            StringEqualDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1826_VALUE.p() }),
        );
        let length = Self::unchecked_parameter(this, StringEqualDescriptorParameterIndices::Length);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        StringBuiltinsAssembler::generate_string_equal(this as *mut StringBuiltinsAssembler, left, right, length);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringEqualDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: StringEqualDescriptorParameterIndices) -> TNode<IntPtrT> {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
    }
}

impl rt::Destroy for WasmJSStringEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSStringEqualAssembler) { WasmJSStringEqualAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn WasmStringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmStringAddNoMapCheckAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmStringAdd_NoMapCheck".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1026,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmStringAdd_NoMapCheck);
        WasmStringAddNoMapCheckAssembler::generate_wasm_string_add_no_map_check_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAddNoMapCheckAssembler {
    pub base: StringBuiltinsAssembler,
}

impl WasmStringAddNoMapCheckAssembler {
    pub unsafe fn generate_wasm_string_add_no_map_check_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_32::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_197_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_32::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_473_VALUE.p() }),
        );
        let context = Self::unchecked_parameter(this, ArrayIncludesHoleyDoublesDescriptorParameterIndices_32::Context);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(StringBuiltinsAssembler::string_add(
                this as *mut StringBuiltinsAssembler,
                context,
                left,
                right,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_32,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_32,
    ) -> TNodeSmiContext {
        CodeAssembler::unchecked_parameter::<Union<Smi, Context>>(
            &raw mut (*this).base.base.base_code_assembler,
            index as i32,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmStringAddNoMapCheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringAddNoMapCheckAssembler) { WasmStringAddNoMapCheckAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn WasmStringCompare(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmStringCompareAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmStringCompare".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1035,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmStringCompare);
        WasmStringCompareAssembler::generate_wasm_string_compare_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCompareAssembler {
    pub base: StringBuiltinsAssembler,
}

impl WasmStringCompareAssembler {
    pub unsafe fn generate_wasm_string_compare_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1947_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_104_VALUE.p() }),
        );
        StringBuiltinsAssembler::generate_string_relational_comparison(
            this as *mut StringBuiltinsAssembler,
            left,
            right,
            StringBuiltinsAssemblerStringComparison::Compare,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmStringCompareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringCompareAssembler) { WasmStringCompareAssembler::destroy(this) }
}

impl Generate {
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    pub unsafe fn StringFromCodePointAt(state: *mut CodeAssemblerState) {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        rt::object!(assembler = StringFromCodePointAtAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringFromCodePointAt".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1052,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringFromCodePointAt);
        StringFromCodePointAtAssembler::generate_string_from_code_point_at_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAtAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringFromCodePointAtAssembler {
    pub unsafe fn generate_string_from_code_point_at_impl(this: *mut Self) {
        let receiver = Self::parameter(
            this,
            StringAtAsStringDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_863_VALUE.p() }),
        );
        let position = Self::unchecked_parameter(this, StringAtAsStringDescriptorParameterIndices::Position);
        // TODO(sigurds) Figure out if passing length as argument pays off.
        let length = CodeStubAssembler::load_string_length_as_word(&raw mut (*this).base.base, receiver);
        // Load the character code at the {position} from the {receiver}.
        let code = StringBuiltinsAssembler::load_surrogate_pair_at(
            this as *mut StringBuiltinsAssembler,
            receiver,
            length,
            position,
            UnicodeEncoding::UTF16,
        );
        // Create a String from the UTF16 encoded code point
        let result = StringBuiltinsAssembler::string_from_single_utf16_encoded_code_point(
            this as *mut StringBuiltinsAssembler,
            code,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(result),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringAtAsStringDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: StringAtAsStringDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StringFromCodePointAtAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringFromCodePointAtAssembler) { StringFromCodePointAtAssembler::destroy(this) }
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
        rt::object!(assembler = StringFromCharCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringFromCharCode".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1072,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringFromCharCode);
        StringFromCharCodeAssembler::generate_string_from_char_code_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringFromCharCodeAssembler {
    pub unsafe fn generate_string_from_char_code_impl(this: *mut Self) {
        // TODO(ishell): use constants from Descriptor once the JSFunction linkage
        // arguments are reordered.
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117::JSActualArgumentsCount,
        );
        let mut context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1280_VALUE.p() }),
        );
        rt::local!(arguments = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let unsigned_argc = CodeAssembler::unsigned(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                &raw mut (*this).base.base,
                CodeStubArguments::get_length_without_receiver(arguments),
            )),
        );
        // Check if we have exactly one argument (plus the implicit receiver), i.e.
        // if the parent frame is not an inlined arguments frame.
        rt::object!(
            if_oneargument = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notoneargument = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubArguments::get_length_without_receiver(arguments)),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    1,
                )),
            )),
            if_oneargument,
            if_notoneargument,
            BranchHint::None,
        );
        bind_2!(this, if_oneargument);
        // Single argument case, perform fast single character string cache lookup
        // for one-byte code units, or fall back to creating a single character
        // string on the fly otherwise.
        let code = TNode::<Object>::from_t_node_js_any(CodeStubArguments::at_index_i32(arguments, 0));
        let code32 = CodeStubAssembler::truncate_tagged_to_word32(&raw mut (*this).base.base, context, code);
        const { assert!(String::MAX_UTF16_CODE_UNIT == MAX_UINT16) };
        let mut code16 = CodeStubAssembler::truncate_word32_to_uint16(&raw mut (*this).base.base, code32);
        let result = CodeStubAssembler::string_from_single_char_code_uint16_t(&raw mut (*this).base.base, code16);
        CodeStubArguments::pop_and_return(arguments, TNode::<UnionHeapNumberBigInt>::from_t_node_string(result));
        let mut code16 = TNode::<Word32T>::new();
        bind_2!(this, if_notoneargument);
        {
            rt::object!(
                two_byte = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Assume that the resulting string contains only one-byte characters.
            let mut one_byte_result = TNode::<String>::from_t_node_seq_one_byte_string_union(
                TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    unsigned_argc,
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_max_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            // Iterate over the incoming arguments, converting them to 8-bit character
            // codes. Stop if any of the conversions generates a code that doesn't fit
            // in 8 bits.
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_max_index as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base.base_code_assembler),
            );
            {
                rt::temp!(t, function_104);
                function_104::construct::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>(
                    t.p(),
                    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
                        this_: this,
                        context: &raw mut context,
                        code16: &raw mut code16,
                        two_byte,
                        var_max_index,
                        one_byte_result: &raw mut one_byte_result,
                    },
                );
                CodeStubArguments::for_each_code_assembler_variable(
                    arguments,
                    &raw const vars,
                    t.live(),
                    TNode::<IntPtrT>::new(),
                    TNode::<IntPtrT>::new(),
                );
            }
            CodeStubArguments::pop_and_return(
                arguments,
                TNode::<UnionHeapNumberBigInt>::from_t_node_string(one_byte_result),
            );
            bind_2!(this, two_byte);
            // At least one of the characters in the string requires a 16-bit
            // representation.  Allocate a SeqTwoByteString to hold the resulting
            // string.
            let mut two_byte_result = TNode::<String>::from_t_node_seq_two_byte_string_union(
                TorqueGeneratedExportedMacrosAssembler::AllocateSeqTwoByteString(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    unsigned_argc,
                ),
            );
            // Copy the characters that have already been put in the 8-bit string into
            // their corresponding positions in the new 16-bit string.
            let zero = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0);
            StringBuiltinsAssembler::copy_string_characters::<String>(
                this as *mut StringBuiltinsAssembler,
                one_byte_result,
                two_byte_result,
                zero,
                zero,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                StringEncoding::ONE_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            // Write the character that caused the 8-bit to 16-bit fault.
            let max_index_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            CodeAssembler::store_no_write_barrier_with_value(
                &raw mut (*this).base.base.base_code_assembler,
                MachineRepresentation::Word16,
                two_byte_result.to_node_ptr(),
                max_index_offset.to_node_ptr(),
                code16.to_node_ptr(),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_max_index,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
                ),
            );
            // Resume copying the passed-in arguments from the same place where the
            // 8-bit copy stopped, but this time copying over all of the characters
            // using a 16-bit representation.
            {
                rt::temp!(t, function_104);
                function_104::construct::<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>(
                    t.p(),
                    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
                        this_: this,
                        context: &raw mut context,
                        var_max_index,
                        two_byte_result: &raw mut two_byte_result,
                    },
                );
                CodeStubArguments::for_each_code_assembler_variable(
                    arguments,
                    &raw const vars,
                    t.live(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_max_index),
                    TNode::<IntPtrT>::new(),
                );
            }
            CodeStubArguments::pop_and_return(
                arguments,
                TNode::<UnionHeapNumberBigInt>::from_t_node_string(two_byte_result),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
    pub this_: *mut StringFromCharCodeAssembler,
    pub context: *mut TNode<Context>,
    pub code16: *mut TNode<Word32T>,
    pub two_byte: *mut CodeAssemblerLabel,
    pub var_max_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub one_byte_result: *mut TNode<String>,
}

impl StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        let code32 =
            CodeStubAssembler::truncate_tagged_to_word32(&raw mut (*(*this).this_).base.base, *(*this).context, arg);
        const { assert!(String::MAX_UTF16_CODE_UNIT == MAX_UINT16) };
        *(*this).code16 = TNode::<Word32T>::from_t_node_uint16_t(CodeStubAssembler::truncate_word32_to_uint16(
            &raw mut (*(*this).this_).base.base,
            code32,
        ));
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                *(*this).code16,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*(*this).this_).base.base.base_code_assembler,
                    String::MAX_ONE_BYTE_CHAR_CODE,
                )),
            )),
            (*this).two_byte,
            GotoHint::None,
        );
        // The {code16} fits into the SeqOneByteString {one_byte_result}.
        let offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*(*this).this_).base.base,
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
            ElementsKind::UINT8_ELEMENTS,
            SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            MachineRepresentation::Word8,
            (*(*this).one_byte_result).to_node_ptr(),
            offset.to_node_ptr(),
            (*(*this).code16).to_node_ptr(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            (*this).var_max_index,
            CodeAssembler::int_ptr_add(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
                CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, 1),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
    pub this_: *mut StringFromCharCodeAssembler,
    pub context: *mut TNode<Context>,
    pub var_max_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub two_byte_result: *mut TNode<String>,
}

impl StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        let code32 =
            CodeStubAssembler::truncate_tagged_to_word32(&raw mut (*(*this).this_).base.base, *(*this).context, arg);
        const { assert!(String::MAX_UTF16_CODE_UNIT == MAX_UINT16) };
        let code16 = CodeStubAssembler::truncate_word32_to_uint16(&raw mut (*(*this).this_).base.base, code32);
        let offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*(*this).this_).base.base,
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
            ElementsKind::UINT16_ELEMENTS,
            SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            MachineRepresentation::Word16,
            (*(*this).two_byte_result).to_node_ptr(),
            offset.to_node_ptr(),
            code16.to_node_ptr(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            (*this).var_max_index,
            CodeAssembler::int_ptr_add(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_max_index),
                CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, 1),
            ),
        );
    }
}

impl StringFromCharCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
    ) -> TNode<Int32T> {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StringFromCharCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringFromCharCodeAssembler) { StringFromCharCodeAssembler::destroy(this) }
}

impl Call_2<TNode<Object>> for StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: TNode<Object>) {
        StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure::call(this, arg)
    }
}

impl Call_2<TNode<Object>> for StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: TNode<Object>) {
        StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2::call(this, arg)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn maybe_call_function_at_symbol(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<UnionHeapNumberBigInt>,
        maybe_string: TNode<Object>,
        symbol: Handle<Symbol>,
        additional_property_to_check: DescriptorIndexNameValue,
        regexp_call: *const function_6,
        generic_call: *const function_95,
    ) {
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(object),
            )),
            out,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base_code_assembler,
                        object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            out,
            GotoHint::None,
        );
        // Take the fast path for RegExps.
        // There's two conditions: {object} needs to be a fast regexp, and
        // {maybe_string} must be a string (we can't call ToString on the fast path
        // since it may mutate {object}).
        {
            rt::object!(
                stub_call = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                slow_lookup = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let heap_object = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    object,
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(maybe_string),
                )),
                slow_lookup,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                    this as *mut CodeStubAssembler,
                    cast_2!(this, maybe_string),
                )),
                slow_lookup,
                GotoHint::None,
            );
            // Note we don't run a full (= permissive) check here, because passing the
            // check implies calling the fast variants of target builtins, which assume
            // we've already made their appropriate fast path checks. This is not the
            // case though; e.g.: some of the target builtins access flag getters.
            // TODO(jgruber): Handle slow flag accesses on the fast path and make this
            // permissive.
            rt::object!(
                regexp_asm =
                    RegExpBuiltinsAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
            );
            RegExpBuiltinsAssembler::branch_if_fast_regexp(
                regexp_asm,
                context,
                heap_object,
                CodeStubAssembler::load_map(this as *mut CodeStubAssembler, heap_object),
                FlagsFooEnum::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
                optional::<DescriptorIndexNameValue>::from_v_ref(additional_property_to_check),
                stub_call,
                slow_lookup,
            );
            bind!(this, stub_call);
            // TODO(jgruber): Add a no-JS scope once it exists.
            function_6::call(regexp_call);
            bind!(this, slow_lookup);
        }
        // Fall back to a slow lookup of {heap_object[symbol]}.
        //
        // The spec uses get_method({heap_object}, {symbol}), which has a few quirks:
        // * null values are turned into undefined, and
        // * an exception is thrown if the value is not undefined, null, or callable.
        // We handle the former by jumping to {out} for null values as well, while
        // the latter is already handled by the Call({maybe_func}) operation.
        let maybe_func = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            this as *mut CodeStubAssembler,
            context,
            object,
            Handle::<Name>::from_handle::<Symbol>(symbol),
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                maybe_func,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1642_VALUE.p() }),
            )),
            out,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                maybe_func,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1134_VALUE.p() }),
            )),
            out,
            GotoHint::None,
        );
        // Attempt to call the function.
        function_95::call(generic_call, maybe_func);
        bind!(this, out);
    }

    pub unsafe fn index_of_dollar_char(this: *mut Self, context: TNode<Context>, string: TNode<String>) -> TNode<Smi> {
        let dollar_string = TNode::<String>::from_t_node_internalized_string(CodeAssembler::heap_constant_no_hole::<
            InternalizedString,
        >(
            &raw mut (*this).base.base_code_assembler,
            FactoryBase::<Factory>::dollar_string::<Isolate>(Isolate::factory(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )) as *mut FactoryBase<Factory>),
        ));
        let dollar_ix =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, String, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::StringIndexOf,
                    TNode::<Object>::from_t_node_context(context),
                    string,
                    dollar_string,
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
                ),
                rt::EMPTY.as_ptr(),
            ));
        dollar_ix
    }

    /// https://tc39.es/ecma262/#sec-getsubstitution
    pub unsafe fn get_substitution(
        this: *mut Self,
        context: TNode<Context>,
        subject_string: TNode<String>,
        match_start_index: TNode<Smi>,
        match_end_index: TNode<Smi>,
        replace_string: TNode<String>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(replace_string, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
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
        // In this primitive implementation we simply look for the next '$' char in
        // {replace_string}. If it doesn't exist, we can simply return
        // {replace_string} itself. If it does, then we delegate to
        // String::get_substitution, passing in the index of the first '$' to avoid
        // repeated scanning work.
        // TODO(jgruber): Possibly extend this in the future to handle more complex
        // cases without runtime calls.

        let dollar_index = Self::index_of_dollar_char(this, context, replace_string);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::smi_is_negative(this, dollar_index)),
            out,
            runtime,
            BranchHint::None,
        );
        bind!(this, runtime);
        let matched = CodeAssembler::call_builtin_t_node_object::<String, IntPtrT, IntPtrT, Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::StringSubstring,
            TNode::<Object>::from_t_node_context(context),
            subject_string,
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, match_start_index),
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, match_end_index),
        );
        let replacement_string =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_string(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::GetSubstitution,
                    TNode::<Object>::from_t_node_context(context),
                    matched,
                    subject_string,
                    match_start_index,
                    replace_string,
                    dollar_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<String>::assign(var_result, replacement_string);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        TypedCodeAssemblerVariable::<String>::value(var_result)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.replace
    pub unsafe fn StringPrototypeReplace(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        rt::object!(assembler = StringPrototypeReplaceAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringPrototypeReplace".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1287,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringPrototypeReplace);
        StringPrototypeReplaceAssembler::generate_string_prototype_replace_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringPrototypeReplaceAssembler {
    pub unsafe fn generate_string_prototype_replace_impl(this: *mut Self) {
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1928_VALUE.p() }),
        );
        let search = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Search,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1414_VALUE.p() }),
        );
        let replace = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Replace,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_393_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_635_VALUE.p() }),
        );
        let smi_zero = CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0);
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            receiver,
            c"String.prototype.replace".as_ptr(),
        );
        // Redirect to replacer method if {search} is an Object and
        // {search[@@replace]} is not undefined.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let if_regexp_call = StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure {
                this_: this,
                context,
                search,
                receiver,
                replace,
            };
            let if_generic_call = StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2 {
                this_: this,
                context,
                search,
                receiver,
                replace,
            };
            {
                rt::temp!(t, function_6);
                rt::temp!(t_2, function_95);
                StringBuiltinsAssembler::maybe_call_function_at_symbol(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    search,
                    TNode::<Object>::from_t_node_js_any(receiver),
                    FactoryBase::<Factory>::replace_symbol::<Isolate>(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_code_assembler,
                    ))
                        as *mut FactoryBase<Factory>),
                    DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::SYMBOL_REPLACE_FUNCTION_DESCRIPTOR_INDEX,
                        name_root_index: RootIndex::kreplace_symbol,
                        expected_value_context_index: ContextField::REGEXP_REPLACE_FUNCTION_INDEX as i32,
                    },
                    {
                        function_6::construct::<StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure>(
                            t.p(),
                            if_regexp_call,
                        );
                        t.live()
                    },
                    {
                        function_95::construct::<
                            StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2,
                        >(t_2.p(), if_generic_call);
                        t_2.live()
                    },
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, next);
        }
        // Convert {receiver} and {search} to strings.

        let subject_string = CodeStubAssembler::to_string_inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(receiver),
        );
        let search_string = CodeStubAssembler::to_string_inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(search),
        );
        let subject_length = CodeStubAssembler::load_string_length_as_word(&raw mut (*this).base.base, subject_string);
        let search_length = CodeStubAssembler::load_string_length_as_word(&raw mut (*this).base.base, search_string);
        // Fast-path single-char {search}, long cons {receiver}, and simple string
        // {replace}.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(search_length),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        1,
                    )),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(subject_length),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        0xFF,
                    )),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_js_any(replace),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base.base_code_assembler,
                            replace,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                next,
                GotoHint::None,
            );
            let replace_string = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_string_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    replace,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let subject_instance_type = CodeStubAssembler::load_instance_type(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_string(subject_string),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_cons_string_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(subject_instance_type),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_positive_smi(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_smi(StringBuiltinsAssembler::index_of_dollar_char(
                        this as *mut StringBuiltinsAssembler,
                        context,
                        replace_string,
                    )),
                )),
                next,
                GotoHint::None,
            );
            // Searching by traversing a cons string tree and replace with cons of
            // slices works only when the replaced string is a single character, being
            // replaced by a simple string and only pays off for long strings.
            // TODO(jgruber): Reevaluate if this is still beneficial.
            // TODO(jgruber): TailCallRuntime when it correctly handles adapter frames.
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_t_node_t_node::<String, String, String>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::StringReplaceOneCharWithString,
                    TNode::<Object>::from_t_node_context(context),
                    subject_string,
                    search_string,
                    replace_string,
                ),
            );
            bind_2!(this, next);
        }
        // TODO(jgruber): Extend StringIndexOf to handle two-byte strings and
        // longer substrings - we can handle up to 8 chars (one-byte) / 4 chars
        // (2-byte).

        let match_start_index =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, String, Smi, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    builtin::StringIndexOf,
                    TNode::<Object>::from_t_node_context(context),
                    subject_string,
                    search_string,
                    smi_zero,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Early exit if no match found.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                return_subject = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(StringBuiltinsAssembler::smi_is_negative(
                    this as *mut StringBuiltinsAssembler,
                    match_start_index,
                )),
                next,
                GotoHint::None,
            );
            // The spec requires to perform ToString(replace) if the {replace} is not
            // callable even if we are going to exit here.
            // Since ToString() being applied to Smi does not have side effects for
            // numbers we can skip it.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_js_any(replace),
                )),
                return_subject,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable_map(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::load_map(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base.base_code_assembler,
                                replace,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                )),
                return_subject,
                GotoHint::None,
            );
            // TODO(jgruber): Could introduce ToStringSideeffectsStub which only
            // performs observable parts of ToString.
            CodeStubAssembler::to_string_inline(
                &raw mut (*this).base.base,
                context,
                TNode::<Object>::from_t_node_js_any(replace),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, return_subject);
            bind_2!(this, return_subject);
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Object>::from_t_node_string(subject_string),
            );
            bind_2!(this, next);
        }
        let match_end_index = CodeStubAssembler::smi_add(
            &raw mut (*this).base.base,
            match_start_index,
            CodeStubAssembler::smi_from_int_ptr(&raw mut (*this).base.base, search_length),
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(
                TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::empty_string_constant(
                    &raw mut (*this).base.base
                )),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        // Compute the prefix.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base,
                    match_start_index,
                    smi_zero,
                )),
                next,
                GotoHint::None,
            );
            let prefix =
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::call_builtin_t_node_object::<String, IntPtrT, IntPtrT, Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        builtin::StringSubstring,
                        TNode::<Object>::from_t_node_context(context),
                        subject_string,
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                        CodeStubAssembler::smi_untag(&raw mut (*this).base.base, match_start_index),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<String>::assign(var_result, prefix);
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, next);
        }
        // Compute the string to replace with.

        rt::object!(
            if_iscallablereplace = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notcallablereplace = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(replace),
            )),
            if_notcallablereplace,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable_map(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_map(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base.base_code_assembler,
                            replace,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            )),
            if_iscallablereplace,
            if_notcallablereplace,
            BranchHint::None,
        );
        bind_2!(this, if_iscallablereplace);
        let replacement = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_context::<
            UnionHeapNumberBigInt,
            String,
            Smi,
            String,
        >(
            &raw mut (*this).base.base,
            context,
            replace,
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
            search_string,
            match_start_index,
            subject_string,
        ));
        let replacement_string = CodeStubAssembler::to_string_inline(&raw mut (*this).base.base, context, replacement);
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_builtin::<String, String, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    builtin::StringAdd_NoMapCheck,
                    TNode::<Object>::from_t_node_context(context),
                    TypedCodeAssemblerVariable::<String>::value(var_result),
                    replacement_string,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, out);
        bind_2!(this, if_notcallablereplace);
        let replace_string = CodeStubAssembler::to_string_inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(replace),
        );
        let replacement = TNode::<Object>::from_t_node_string(StringBuiltinsAssembler::get_substitution(
            this as *mut StringBuiltinsAssembler,
            context,
            subject_string,
            match_start_index,
            match_end_index,
            replace_string,
        ));
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_builtin::<String, Object, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    builtin::StringAdd_NoMapCheck,
                    TNode::<Object>::from_t_node_context(context),
                    TypedCodeAssemblerVariable::<String>::value(var_result),
                    replacement,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, out);
        bind_2!(this, out);
        let suffix = CodeAssembler::call_builtin_t_node_object::<String, IntPtrT, IntPtrT, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::StringSubstring,
            TNode::<Object>::from_t_node_context(context),
            subject_string,
            CodeStubAssembler::smi_untag(&raw mut (*this).base.base, match_end_index),
            subject_length,
        );
        let result = CodeAssembler::call_builtin::<String, Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::StringAdd_NoMapCheck,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<String>::value(var_result),
            suffix,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure {
    pub this_: *mut StringPrototypeReplaceAssembler,
    pub context: TNode<Context>,
    pub search: TNode<UnionHeapNumberBigInt>,
    pub receiver: TNode<UnionHeapNumberBigInt>,
    pub replace: TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::return_(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            CodeAssembler::call_builtin_t_node_object::<
                UnionHeapNumberBigInt,
                UnionHeapNumberBigInt,
                UnionHeapNumberBigInt,
                Object,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                builtin::RegExpReplace,
                TNode::<Object>::from_t_node_context((*this).context),
                (*this).search,
                (*this).receiver,
                (*this).replace,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2 {
    pub this_: *mut StringPrototypeReplaceAssembler,
    pub context: TNode<Context>,
    pub search: TNode<UnionHeapNumberBigInt>,
    pub receiver: TNode<UnionHeapNumberBigInt>,
    pub replace: TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        CodeAssembler::return_(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(
                CodeStubAssembler::call_js_any_t_node::<Object, UnionHeapNumberBigInt>(
                    &raw mut (*(*this).this_).base.base,
                    (*this).context,
                    fn_,
                    (*this).search,
                    (*this).receiver,
                    (*this).replace,
                ),
            ),
        );
    }
}

impl StringPrototypeReplaceAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.replace
    }
}

impl rt::Destroy for StringPrototypeReplaceAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeReplaceAssembler) { StringPrototypeReplaceAssembler::destroy(this) }
}

impl roundtrip_command::Call for StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure::call(this)
    }
}

impl builtins_array_gen::Call<TNode<Object>, ()>
    for StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        StringPrototypeReplaceAssemblerGenerateStringPrototypeReplaceImplClosure_2::call(this, fn_)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.matchAll
    pub unsafe fn StringPrototypeMatchAll(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        rt::object!(assembler = StringPrototypeMatchAllAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringPrototypeMatchAll".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1452,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringPrototypeMatchAll);
        StringPrototypeMatchAllAssembler::generate_string_prototype_match_all_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringPrototypeMatchAllAssembler {
    pub unsafe fn generate_string_prototype_match_all_impl(this: *mut Self) {
        let method_name: *const i8 = c"String.prototype.matchAll".as_ptr();
        let mut context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1720_VALUE.p() }),
        );
        let mut maybe_regexp = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::Regexp,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1518_VALUE.p() }),
        );
        let mut receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_488_VALUE.p() }),
        );
        let mut native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        // 1. Let O be ? RequireObjectCoercible(this value).
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            receiver,
            method_name,
        );
        rt::object!(
            regexp_asm = RegExpMatchAllAssembler::construct(CodeAssembler::state(
                &raw mut (*this).base.base.base_code_assembler
            ))
        );
        {
            rt::object!(
                fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                slow = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                throw_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                throw_flags_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                maybe_call_matcher = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // 2. If regexp is an Object, then
            //   a. Let isRegExp be ? IsRegExp(regexp).
            //   b. If isRegExp is true, then
            //     i. Let flags be ? Get(regexp, "flags").
            //    ii. Perform ? RequireObjectCoercible(flags).
            //   iii. If ? ToString(flags) does not contain "g", throw a
            //        type_error exception.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_js_any(maybe_regexp),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base.base_code_assembler,
                            maybe_regexp,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                next,
                GotoHint::None,
            );
            let heap_maybe_regexp = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    maybe_regexp,
                    rt::EMPTY.as_ptr(),
                ),
            );
            RegExpBuiltinsAssembler::branch_if_fast_regexp_for_match(
                regexp_asm as *mut RegExpBuiltinsAssembler,
                context,
                TNode::<HeapObject>::from_t_node_js_any_not_smi(heap_maybe_regexp),
                fast,
                slow,
            );
            bind_2!(this, fast);
            let is_global = RegExpBuiltinsAssembler::fast_flag_getter(
                regexp_asm as *mut RegExpBuiltinsAssembler,
                <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_regexp_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionBigInt_2>(
                        &raw mut (*this).base.base.base_code_assembler,
                        heap_maybe_regexp,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                JSRegExpFlag::Global,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_global),
                maybe_call_matcher,
                throw_exception,
                BranchHint::None,
            );
            bind_2!(this, slow);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsRegExp(
                    &raw mut (*regexp_asm).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(heap_maybe_regexp),
                )),
                maybe_call_matcher,
                GotoHint::None,
            );
            let flags = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                &raw mut (*this).base.base,
                context,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(heap_maybe_regexp),
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::flags_string::<Isolate>(
                    Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler))
                        as *mut FactoryBase<Factory>,
                )),
            ));
            // TODO(syg): Implement a RequireObjectCoercible with more flexible error
            // messages.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                    &raw mut (*this).base.base,
                    flags,
                )),
                throw_flags_exception,
                GotoHint::None,
            );
            let flags_string = CodeStubAssembler::to_string_inline(&raw mut (*this).base.base, context, flags);
            let global_char_string =
                CodeAssembler::string_constant(&raw mut (*this).base.base.base_code_assembler, c"g".as_ptr());
            let global_ix =
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::call_builtin_t_node_object::<String, String, Smi, Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        builtin::StringIndexOf,
                        TNode::<Object>::from_t_node_context(context),
                        flags_string,
                        global_char_string,
                        CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base,
                    global_ix,
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, -1),
                )),
                throw_exception,
                maybe_call_matcher,
                BranchHint::None,
            );
            bind_2!(this, throw_exception);
            CodeStubAssembler::throw_type_error(
                &raw mut (*this).base.base,
                context,
                MessageTemplate::RegExpGlobalInvokedOnNonGlobal,
                method_name,
                std::ptr::null::<i8>(),
            );
            bind_2!(this, throw_flags_exception);
            CodeStubAssembler::throw_type_error(
                &raw mut (*this).base.base,
                context,
                MessageTemplate::StringMatchAllNullOrUndefinedFlags,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            //   a. Let matcher be ? GetMethod(regexp, %Symbol.matchAll%).
            //   b. If matcher is not undefined, then
            //     i. Return ? Call(matcher, regexp, « O »).
            bind_2!(this, maybe_call_matcher);
            let if_regexp_call = StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure {
                this_: this,
                receiver: &raw mut receiver,
                context: &raw mut context,
                native_context: &raw mut native_context,
                maybe_regexp: &raw mut maybe_regexp,
            };
            let if_generic_call = StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2 {
                this_: this,
                context,
                maybe_regexp,
                receiver,
            };
            {
                rt::temp!(t, function_6);
                rt::temp!(t_2, function_95);
                StringBuiltinsAssembler::maybe_call_function_at_symbol(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    maybe_regexp,
                    TNode::<Object>::from_t_node_js_any(receiver),
                    FactoryBase::<Factory>::match_all_symbol::<Isolate>(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_code_assembler,
                    ))
                        as *mut FactoryBase<Factory>),
                    DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::SYMBOL_MATCH_ALL_FUNCTION_DESCRIPTOR_INDEX,
                        name_root_index: RootIndex::kmatch_all_symbol,
                        expected_value_context_index: ContextField::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32,
                    },
                    {
                        function_6::construct::<
                            StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure,
                        >(t.p(), if_regexp_call);
                        t.live()
                    },
                    {
                        function_95::construct::<
                            StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2,
                        >(t_2.p(), if_generic_call);
                        t_2.live()
                    },
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, next);
        }
        // 3. Let S be ? ToString(O).
        let s = CodeStubAssembler::to_string_inline(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(receiver),
        );
        // 4. Let rx be ? RegExpCreate(R, "g").
        let rx = TorqueGeneratedExportedMacrosAssembler::RegExpCreate(
            &raw mut (*regexp_asm).base.base.base_torque_generated_exported_macros_assembler,
            context,
            native_context,
            maybe_regexp,
            CodeAssembler::string_constant(&raw mut (*this).base.base.base_code_assembler, c"g".as_ptr()),
        );
        // 5. Return ? Invoke(rx, %Symbol.matchAll%, « S »).
        let match_all_func = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            &raw mut (*this).base.base,
            context,
            rx,
            Handle::<Name>::from_handle::<Symbol>(FactoryBase::<Factory>::match_all_symbol::<Isolate>(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler))
                    as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_js_any::<Object, String>(
                &raw mut (*this).base.base,
                context,
                match_all_func,
                rx,
                s,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure {
    pub this_: *mut StringPrototypeMatchAllAssembler,
    pub receiver: *mut TNode<UnionHeapNumberBigInt>,
    pub context: *mut TNode<Context>,
    pub native_context: *mut TNode<NativeContext>,
    pub maybe_regexp: *mut TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // maybe_call_function_at_symbol guarantees fast path is chosen only if
        // maybe_regexp is a fast regexp and receiver is a string.
        let s = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_string_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                *(*this).receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::return_(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(TorqueGeneratedExportedMacrosAssembler::RegExpPrototypeMatchAllImpl(
                &raw mut (*(*this).this_).base.base.base_torque_generated_exported_macros_assembler,
                *(*this).context,
                *(*this).native_context,
                *(*this).maybe_regexp,
                TNode::<UnionHeapNumberBigInt>::from_t_node_string(s),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2 {
    pub this_: *mut StringPrototypeMatchAllAssembler,
    pub context: TNode<Context>,
    pub maybe_regexp: TNode<UnionHeapNumberBigInt>,
    pub receiver: TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        CodeAssembler::return_(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(
                CodeStubAssembler::call_js_any_js_any::<Object, UnionHeapNumberBigInt>(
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

impl StringPrototypeMatchAllAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
    }
}

impl rt::Destroy for StringPrototypeMatchAllAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeMatchAllAssembler) { StringPrototypeMatchAllAssembler::destroy(this) }
}

impl roundtrip_command::Call for StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure::call(this)
    }
}

impl builtins_array_gen::Call<TNode<Object>, ()>
    for StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        StringPrototypeMatchAllAssemblerGenerateStringPrototypeMatchAllImplClosure_2::call(this, fn_)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn string_to_array(
        this: *mut Self,
        context: TNode<NativeContext>,
        subject_string: TNode<String>,
        subject_length: TNode<Smi>,
        limit_number: TNodeNumber,
    ) -> TNode<JSArray> {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            fill_thehole_and_call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            result_array = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(subject_string),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_one_byte_string_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Try to use cached one byte characters.
        {
            let length_smi: TNode<Smi> = {
                rt::temp!(t, function_2<TNode<Smi>>);
                rt::temp!(t_2, function_2<TNode<Smi>>);
                CodeStubAssembler::select::<Smi, { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_number(limit_number),
                    ),
                    {
                        function_2::<TNode<Smi>>::construct::<StringBuiltinsAssemblerStringToArrayClosure>(
                            t.p(),
                            StringBuiltinsAssemblerStringToArrayClosure { this_: this, limit_number, subject_length },
                        );
                        t.live()
                    },
                    {
                        function_2::<TNode<Smi>>::construct::<StringBuiltinsAssemblerStringToArrayClosure_2>(
                            t_2.p(),
                            StringBuiltinsAssemblerStringToArrayClosure_2 { subject_length },
                        );
                        t_2.live()
                    },
                    BranchHint::None,
                )
            };
            let length = CodeStubAssembler::smi_to_int_ptr(this as *mut CodeStubAssembler, length_smi);
            rt::object!(
                to_direct = ToDirectStringAssembler::construct(
                    CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                    subject_string,
                    FlagsFooEnum::new()
                )
            );
            ToDirectStringAssembler::try_to_direct(to_direct, call_runtime);
            // The extracted direct string may be two-byte even though the wrapping
            // string is one-byte.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(ToDirectStringAssembler::is_one_byte(to_direct)),
                call_runtime,
                GotoHint::None,
            );
            let mut elements = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                        this as *mut CodeStubAssembler,
                        ElementsKind::PACKED_ELEMENTS,
                        length,
                        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                        optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // The allocation above may have internalized a shared subject, forwarding
            // it to a ThinString or freeing an external resource, which would leave
            // the pointer below pointing at unrelated heap data.
            ToDirectStringAssembler::bail_if_transitioned(to_direct, fill_thehole_and_call_runtime);
            // Don't allocate anything while {string_data} is live!
            let mut string_data = ToDirectStringAssembler::pointer_to_data(to_direct, fill_thehole_and_call_runtime);
            let mut string_data_offset = ToDirectStringAssembler::offset(to_direct);
            {
                rt::temp!(t, function_91);
                CodeStubAssembler::build_fast_loop(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    length,
                    {
                        function_91::construct::<StringBuiltinsAssemblerStringToArrayClosure_3>(
                            t.p(),
                            StringBuiltinsAssemblerStringToArrayClosure_3 {
                                this_: this,
                                string_data: &raw mut string_data,
                                string_data_offset: &raw mut string_data_offset,
                                elements: &raw mut elements,
                            },
                        );
                        t.live()
                    },
                    1,
                    CodeStubAssembler::NO_LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
                this as *mut CodeStubAssembler,
                ElementsKind::PACKED_ELEMENTS,
                context,
            );
            TypedCodeAssemblerVariable::<JSArray>::assign(
                result_array,
                CodeStubAssembler::allocate_js_array_map(
                    this as *mut CodeStubAssembler,
                    array_map,
                    TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
                    length_smi,
                    optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
                    JSArray::HEADER_SIZE,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, fill_thehole_and_call_runtime);
            CodeStubAssembler::fill_fixed_array_with_value(
                this as *mut CodeStubAssembler,
                ElementsKind::PACKED_ELEMENTS,
                elements,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                length,
                RootIndex::TheHoleValue,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_runtime);
        }
        bind!(this, call_runtime);
        TypedCodeAssemblerVariable::<JSArray>::assign(
            result_array,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_function_id::<String, Union<Smi, HeapNumber>, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringToArray,
                    TNode::<Object>::from_t_node_native_context(context),
                    subject_string,
                    limit_number,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        TypedCodeAssemblerVariable::<JSArray>::value(result_array)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerStringToArrayClosure {
    pub this_: *mut StringBuiltinsAssembler,
    pub limit_number: TNodeNumber,
    pub subject_length: TNode<Smi>,
}

impl StringBuiltinsAssemblerStringToArrayClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeStubAssembler::smi_min(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssemblerCheckedNodeNumber::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Union<Smi, HeapNumber>>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                (*this).limit_number,
                rt::EMPTY.as_ptr(),
            )),
            (*this).subject_length,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerStringToArrayClosure_2 {
    pub subject_length: TNode<Smi>,
}

impl StringBuiltinsAssemblerStringToArrayClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> { (*this).subject_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerStringToArrayClosure_3 {
    pub this_: *mut StringBuiltinsAssembler,
    pub string_data: *mut TNode<RawPtrT>,
    pub string_data_offset: *mut TNode<IntPtrT>,
    pub elements: *mut TNode<FixedArray>,
}

impl StringBuiltinsAssemblerStringToArrayClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        // TODO(jkummerow): Implement a CSA version of
        // DisallowGarbageCollection and use that to guard
        // ToDirectStringAssembler.pointer_to_data().
        let char_code = CodeAssembler::load_with_offset_uint8_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            (*(*this).string_data).to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                &raw mut (*(*this).this_).base.base_code_assembler,
                index,
                *(*this).string_data_offset,
            )),
        );
        let entry = CodeStubAssembler::string_from_single_char_code((*this).this_ as *mut CodeStubAssembler, char_code);
        // TODO(ishell): make it possible to skip write barriers here.
        // The single-character strings are in RO space so it should
        // be safe to skip the write barriers.
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).elements,
            index,
            TNode::<Object>::from_t_node_string(entry),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
    }
}

impl Call<TNode<Smi>, 0> for StringBuiltinsAssemblerStringToArrayClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> { StringBuiltinsAssemblerStringToArrayClosure::call(this) }
}

impl Call<TNode<Smi>, 0> for StringBuiltinsAssemblerStringToArrayClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> { StringBuiltinsAssemblerStringToArrayClosure_2::call(this) }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for StringBuiltinsAssemblerStringToArrayClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        StringBuiltinsAssemblerStringToArrayClosure_3::call(this, index)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.split
    pub unsafe fn StringPrototypeSplit(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        rt::object!(assembler = StringPrototypeSplitAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringPrototypeSplit".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1643,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringPrototypeSplit);
        StringPrototypeSplitAssembler::generate_string_prototype_split_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringPrototypeSplitAssembler {
    pub unsafe fn generate_string_prototype_split_impl(this: *mut Self) {
        let separator_arg: i32 = 0;
        let limit_arg: i32 = 1;
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc));
        let mut receiver = CodeStubArguments::get_receiver(args);
        let separator = CodeStubArguments::get_optional_argument_value_i32(args, separator_arg);
        let limit = CodeStubArguments::get_optional_argument_value_i32(args, limit_arg);
        let mut context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_363_VALUE.p() }),
        );
        let smi_zero = CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0);
        TorqueGeneratedExportedMacrosAssembler::RequireObjectCoercible(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(context),
            receiver,
            c"String.prototype.split".as_ptr(),
        );
        // Redirect to splitter method if {separator} is an Object and
        // {separator[@@split]} is not undefined.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let if_regexp_call = StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure {
                args,
                this_: this,
                context: &raw mut context,
                separator: &raw const separator,
                receiver: &raw mut receiver,
                limit: &raw const limit,
            };
            let if_generic_call = StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3 {
                args,
                this_: this,
                context: &raw mut context,
                separator: &raw const separator,
                receiver: &raw mut receiver,
                limit: &raw const limit,
            };
            {
                rt::temp!(t, function_6);
                rt::temp!(t_2, function_95);
                StringBuiltinsAssembler::maybe_call_function_at_symbol(
                    this as *mut StringBuiltinsAssembler,
                    TNode::<Context>::from_t_node_native_context(context),
                    separator,
                    TNode::<Object>::from_t_node_js_any(receiver),
                    FactoryBase::<Factory>::split_symbol::<Isolate>(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_code_assembler,
                    ))
                        as *mut FactoryBase<Factory>),
                    DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::SYMBOL_SPLIT_FUNCTION_DESCRIPTOR_INDEX,
                        name_root_index: RootIndex::ksplit_symbol,
                        expected_value_context_index: ContextField::REGEXP_SPLIT_FUNCTION_INDEX as i32,
                    },
                    {
                        function_6::construct::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure>(
                            t.p(),
                            if_regexp_call,
                        );
                        t.live()
                    },
                    {
                        function_95::construct::<StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3>(
                            t_2.p(),
                            if_generic_call,
                        );
                        t_2.live()
                    },
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, next);
        }
        // String and integer conversions.

        let subject_string = CodeStubAssembler::to_string_inline(
            &raw mut (*this).base.base,
            TNode::<Context>::from_t_node_native_context(context),
            TNode::<Object>::from_t_node_js_any(receiver),
        );
        let limit_number: TNodeNumber = {
            rt::temp!(t, function_2<TNodeNumber>);
            rt::temp!(t_2, function_2<TNodeNumber>);
            CodeStubAssembler::select::<Union<Smi, HeapNumber>, { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                &raw mut (*this).base.base,
                CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_js_any(limit),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1631_VALUE.p() }),
                ),
                {
                    function_2::<TNodeNumber>::construct::<
                        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4,
                    >(
                        t.p(), StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4 { this_: this }
                    );
                    t.live()
                },
                {
                    function_2::<TNodeNumber>::construct::<
                        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2,
                    >(
                        t_2.p(),
                        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2 {
                            this_: this,
                            context,
                            limit,
                        },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        let separator_string = CodeStubAssembler::to_string_inline(
            &raw mut (*this).base.base,
            TNode::<Context>::from_t_node_native_context(context),
            TNode::<Object>::from_t_node_js_any(separator),
        );
        rt::object!(
            return_empty_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_subject_as_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Shortcut for {limit} == 0.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_number(limit_number),
                TNode::<UnionObject>::from_t_node_smi(smi_zero),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_908_VALUE.p() }),
            )),
            return_empty_array,
            GotoHint::None,
        );
        // ECMA-262 says that if {separator} is undefined, the result should
        // be an array of size 1 containing the entire string.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_js_any(separator),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_337_VALUE.p() }),
            )),
            return_subject_as_array,
            GotoHint::None,
        );
        // If the separator string is empty then return the elements in the subject.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::load_string_length_as_smi(&raw mut (*this).base.base, separator_string),
                    smi_zero,
                )),
                next,
                GotoHint::None,
            );
            let subject_length =
                CodeStubAssembler::load_string_length_as_smi(&raw mut (*this).base.base, subject_string);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base,
                    subject_length,
                    smi_zero,
                )),
                return_empty_array,
                GotoHint::None,
            );
            CodeStubArguments::pop_and_return(
                args,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_array(StringBuiltinsAssembler::string_to_array(
                    this as *mut StringBuiltinsAssembler,
                    context,
                    subject_string,
                    subject_length,
                    limit_number,
                )),
            );
            bind_2!(this, next);
        }
        // Fast path for a separator that does not occur in the subject string.
        let first_index =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, String, Smi, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    builtin::StringIndexOf,
                    TNode::<Object>::from_t_node_native_context(context),
                    subject_string,
                    separator_string,
                    smi_zero,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            next_split = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                &raw mut (*this).base.base,
                first_index,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, -1),
            )),
            return_subject_as_array,
            next_split,
            BranchHint::None,
        );
        bind_2!(this, next_split);
        let result =
            CodeAssembler::call_runtime_t_node::<String, String, Union<Smi, HeapNumber>, Smi, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::StringSplit,
                TNode::<Object>::from_t_node_native_context(context),
                subject_string,
                separator_string,
                limit_number,
                first_index,
            );
        CodeStubArguments::pop_and_return(args, result);
        bind_2!(this, return_empty_array);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::load_native_context(
            &raw mut (*this).base.base,
            TNode::<Context>::from_t_node_native_context(context),
        );
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            kind,
            native_context,
        );
        let length = smi_zero;
        let capacity = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0);
        let result = CodeStubAssembler::allocate_js_array_int_ptr_t(
            &raw mut (*this).base.base,
            kind,
            array_map,
            capacity,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_array(result));
        bind_2!(this, return_subject_as_array);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let native_context = CodeStubAssembler::load_native_context(
            &raw mut (*this).base.base,
            TNode::<Context>::from_t_node_native_context(context),
        );
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            kind,
            native_context,
        );
        let length = CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1);
        let capacity = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1);
        let result = CodeStubAssembler::allocate_js_array_int_ptr_t(
            &raw mut (*this).base.base,
            kind,
            array_map,
            capacity,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let fixed_array =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_elements(
                    &raw mut (*this).base.base,
                    TNode::<JSObject>::from_t_node_js_array(result),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            fixed_array,
            0,
            TNode::<Object>::from_t_node_string(subject_string),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_array(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure {
    pub args: *mut CodeStubArguments,
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: *mut TNode<NativeContext>,
    pub separator: *const TNode<UnionHeapNumberBigInt>,
    pub receiver: *mut TNode<UnionHeapNumberBigInt>,
    pub limit: *const TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeStubArguments::pop_and_return(
            (*this).args,
            CodeAssembler::call_builtin_t_node_object::<
                UnionHeapNumberBigInt,
                UnionHeapNumberBigInt,
                UnionHeapNumberBigInt,
                UnionHeapNumberBigInt,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                builtin::RegExpSplit,
                TNode::<Object>::from_t_node_native_context(*(*this).context),
                *(*this).separator,
                *(*this).receiver,
                *(*this).limit,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3 {
    pub args: *mut CodeStubArguments,
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: *mut TNode<NativeContext>,
    pub separator: *const TNode<UnionHeapNumberBigInt>,
    pub receiver: *mut TNode<UnionHeapNumberBigInt>,
    pub limit: *const TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        CodeStubArguments::pop_and_return(
            (*this).args,
            CodeStubAssembler::call_js_any_t_node::<Object, UnionHeapNumberBigInt>(
                &raw mut (*(*this).this_).base.base,
                TNode::<Context>::from_t_node_native_context(*(*this).context),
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
pub struct StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4 {
    pub this_: *mut StringPrototypeSplitAssembler,
}

impl StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        CodeAssembler::number_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, MAX_UINT32 as f64)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2 {
    pub this_: *mut StringPrototypeSplitAssembler,
    pub context: TNode<NativeContext>,
    pub limit: TNode<UnionHeapNumberBigInt>,
}

impl StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        CodeStubAssembler::to_uint32(
            &raw mut (*(*this).this_).base.base,
            TNode::<Context>::from_t_node_native_context((*this).context),
            TNode::<Object>::from_t_node_js_any((*this).limit),
        )
    }
}

impl StringPrototypeSplitAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
        loc: SourceLocation,
    ) -> TNode<NativeContext> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::parameter_native_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.split
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StringPrototypeSplitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeSplitAssembler) { StringPrototypeSplitAssembler::destroy(this) }
}

impl roundtrip_command::Call for StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure::call(this)
    }
}

impl builtins_array_gen::Call<TNode<Object>, ()>
    for StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self, fn_: TNode<Object>) {
        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_3::call(this, fn_)
    }
}

impl Call<TNodeNumber, 0> for StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_4::call(this)
    }
}

impl Call<TNodeNumber, 0> for StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        StringPrototypeSplitAssemblerGenerateStringPrototypeSplitImplClosure_2::call(this)
    }
}

impl Generate {
    pub unsafe fn StringSubstring(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringSubstringAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringSubstring".as_ptr(),
            c"../../src/builtins/builtins-string-gen.cc".as_ptr(),
            1762,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringSubstring);
        StringSubstringAssembler::generate_string_substring_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSubstringAssembler {
    pub base: StringBuiltinsAssembler,
}

impl StringSubstringAssembler {
    pub unsafe fn generate_string_substring_impl(this: *mut Self) {
        let string = Self::parameter(
            this,
            StringSubstringDescriptorParameterIndices::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1934_VALUE.p() }),
        );
        let from = Self::unchecked_parameter(this, StringSubstringDescriptorParameterIndices::From);
        let to = Self::unchecked_parameter(this, StringSubstringDescriptorParameterIndices::To);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(StringBuiltinsAssembler::sub_string_int_ptr_t(
                this as *mut StringBuiltinsAssembler,
                string,
                from,
                to,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuiltinsAssembler::destroy(this as *mut StringBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringSubstringDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        StringBuiltinsAssembler::construct(this as *mut StringBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: StringSubstringDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StringSubstringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringSubstringAssembler) { StringSubstringAssembler::destroy(this) }
}

impl StringBuiltinsAssembler {
    /// Return the |word32| codepoint at {index}. Supports SeqStrings and
    /// ExternalStrings.
    /// TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn load_surrogate_pair_at(
        this: *mut Self,
        string: TNode<String>,
        length: TNode<IntPtrT>,
        index: TNode<IntPtrT>,
        encoding: UnicodeEncoding,
    ) -> TNode<Int32T> {
        rt::object!(
            handle_surrogate_pair = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_result = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_trail = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_result,
            TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::string_char_code_at(
                this as *mut CodeStubAssembler,
                string,
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(index),
                ),
            )),
        );
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_trail,
            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_result),
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0xFC00),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0xD800,
                )),
            )),
            return_result,
            GotoHint::None,
        );
        let next_index = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(next_index),
                TNode::<WordT>::from_t_node_int_ptr_t(length),
            )),
            return_result,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_trail,
            TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::string_char_code_at(
                this as *mut CodeStubAssembler,
                string,
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(next_index),
                ),
            )),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_trail),
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0xFC00),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0xDC00,
                )),
            )),
            handle_surrogate_pair,
            return_result,
            BranchHint::None,
        );
        bind!(this, handle_surrogate_pair);
        let lead = TypedCodeAssemblerVariable::<Int32T>::value(var_result);
        let trail = TypedCodeAssemblerVariable::<Int32T>::value(var_trail);
        // Check that this path is only taken if a surrogate pair is found
        match encoding {
            UnicodeEncoding::UTF16 => {
                // Need to swap the order for big-endian platforms
                TypedCodeAssemblerVariable::<Int32T>::assign(
                    var_result,
                    CodeAssembler::word32_or(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_shl(
                            &raw mut (*this).base.base_code_assembler,
                            trail,
                            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 16),
                        ),
                        lead,
                    ),
                );
            }
            UnicodeEncoding::UTF32 => {
                // Convert UTF16 surrogate pair into |word32| code point, encoded as
                // UTF32.
                let surrogate_offset = CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0x10000 - (0xD800 << 10) - 0xDC00,
                );
                // (lead << 10) + trail + SURROGATE_OFFSET
                TypedCodeAssemblerVariable::<Int32T>::assign(
                    var_result,
                    CodeAssembler::int32_add(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_shl(
                            &raw mut (*this).base.base_code_assembler,
                            lead,
                            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 10),
                        ),
                        CodeAssembler::int32_add(&raw mut (*this).base.base_code_assembler, trail, surrogate_offset),
                    ),
                );
            }
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        bind!(this, return_result);
        TypedCodeAssemblerVariable::<Int32T>::value(var_result)
    }

    pub unsafe fn has_unpaired_surrogate(
        this: *mut Self,
        string: TNode<String>,
        if_indirect: *mut CodeAssemblerLabel,
    ) -> TNode<BoolT> {
        let instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(string),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (IS_INDIRECT_STRING_MASK | UNCACHED_EXTERNAL_STRING_MASK) as i32,
                    ),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_indirect,
            GotoHint::None,
        );
        let string_data = Self::direct_string_data(this, string, TNode::<Word32T>::from_t_node_uint16_t(instance_type));
        let length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, string);
        let has_unpaired_surrogate = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::has_unpaired_surrogate(),
        );
        CodeAssembler::unchecked_cast::<BoolT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_node::<RawPtrT, IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                has_unpaired_surrogate.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Uint32()),
                make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), string_data),
                make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), length),
            ),
        )
    }

    pub unsafe fn replace_unpaired_surrogates(
        this: *mut Self,
        source: TNode<String>,
        dest: TNode<String>,
        if_indirect: *mut CodeAssemblerLabel,
    ) {
        let source_instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_string(source),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Int32T>::from_t_node_uint16_t(source_instance_type),
                    CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (IS_INDIRECT_STRING_MASK | UNCACHED_EXTERNAL_STRING_MASK) as i32,
                    ),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_indirect,
            GotoHint::None,
        );
        let source_data =
            Self::direct_string_data(this, source, TNode::<Word32T>::from_t_node_uint16_t(source_instance_type));
        // The destination string is a freshly allocated TwoByteSeqString, and so is
        // always direct.
        let dest_data = Self::direct_string_data(
            this,
            dest,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
            )),
        );
        let length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, source);
        let replace_unpaired_surrogates = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::replace_unpaired_surrogates(),
        );
        CodeAssembler::call_c_function::<RawPtrT, RawPtrT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            replace_unpaired_surrogates.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::Pointer()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), source_data),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_data),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), length),
        );
    }

    pub unsafe fn branch_if_string_primitive_with_no_custom_iteration(
        this: *mut Self,
        object: TNode<UnionBigInt_2>,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_any_not_smi(object),
            )),
            if_false,
            GotoHint::None,
        );
        // Check that the String iterator hasn't been modified in a way that would
        // affect iteration.
        let protector_cell = CodeStubAssembler::string_iterator_protector_constant(this as *mut CodeStubAssembler);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_cell(protector_cell),
                    offset_of!(PropertyCell, value) as i32,
                )),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base_code_assembler,
                    Protectors::PROTECTOR_VALID,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_20_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyStringCharactersClosure<T> {
    pub type_: *mut MachineType,
    pub from_string: *mut TNode<T>,
    pub this_: *mut StringBuiltinsAssembler,
    pub rep: *mut MachineRepresentation,
    pub to_string: *mut TNode<String>,
    pub index_same: *mut bool,
    pub current_to_offset: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub to_increment: *mut i32,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> CopyStringCharactersClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        let value = CodeAssembler::load_machine_type_with_offset(
            &raw mut (*(*this).this_).base.base_code_assembler,
            *(*this).type_,
            (*(*this).from_string).to_node_ptr(),
            offset.to_node_ptr(),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*(*this).this_).base.base_code_assembler,
            *(*this).rep,
            (*(*this).to_string).to_node_ptr(),
            (if *(*this).index_same {
                offset
            } else {
                TypedCodeAssemblerVariable::<IntPtrT>::value((*this).current_to_offset)
            })
            .to_node_ptr(),
            value,
        );
        if !*(*this).index_same {
            CodeStubAssembler::increment::<IntPtrT>(
                (*this).this_ as *mut CodeStubAssembler,
                (*this).current_to_offset,
                *(*this).to_increment,
            );
        }
    }
}

impl<T: Copy> builtins_array_gen::Call<TNode<IntPtrT>, ()> for CopyStringCharactersClosure<T> {
    #[inline(always)]
    unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) { CopyStringCharactersClosure::<T>::call(this, offset) }
}

impl StringBuiltinsAssembler {
    // LINT.ThenChange(/src/builtins/builtins-string-tsa-inl.h)

    /// A wrapper around copy_string_characters which determines the correct string
    /// encoding, allocates a corresponding sequential string, and then copies the
    /// given character range using copy_string_characters.
    /// |from_string| must be a sequential string.
    /// 0 <= |from_index| <= |from_index| + |character_count| < from_string.length.
    /// |character_count| > 0.
    pub unsafe fn alloc_and_copy_string_characters_raw_ptr_t(
        this: *mut Self,
        mut from: TNode<RawPtrT>,
        mut tagged_source: TNode<String>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        mut if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode<String> {
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            one_byte_sequential = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            two_byte_sequential = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let bail_if_source_transitioned = StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<RawPtrT> {
            this_: this,
            tagged_source: &raw mut tagged_source,
            if_bailout: &raw mut if_bailout,
            _of: std::marker::PhantomData,
        };
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            BranchHint::None,
        );
        // The subject string is a sequential one-byte string.
        bind!(this, one_byte_sequential);
        let result = TNode::<String>::from_t_node_seq_one_byte_string(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<RawPtrT>::call(
            &raw const bail_if_source_transitioned,
        );
        Self::copy_string_characters::<RawPtrT>(
            this,
            from,
            result,
            from_index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
            character_count,
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::ONE_BYTE_ENCODING,
        );
        TypedCodeAssemblerVariable::<String>::assign(var_result, result);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // The subject string is a sequential two-byte string.
        bind!(this, two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                this as *mut CodeStubAssembler,
                from_index,
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            let end_offset = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                start_offset,
                CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    character_count,
                    ElementsKind::UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base_code_assembler,
                end_offset,
                CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 8),
                    ElementsKind::UINT16_ELEMENTS,
                    0,
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(start_offset, &raw mut (*this).base.base_code_assembler)
            );
            let raw_from = from;
            rt::object!(
                first_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_cursor as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                second_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_cursor as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                twobyte = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(start_offset),
                    TNode::<WordT>::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            bind!(this, first_loop);
            let chunk = CodeAssembler::raw_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                raw_from,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
            );
            let c1 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
            ));
            let c2 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    2,
                )),
            ));
            let mut bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, c1, c2);
            let c3 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    4,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c3);
            let c4 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    6,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c4);
            let c5 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    8,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c5);
            let c6 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    10,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c6);
            let c7 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    12,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c7);
            let c8 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    14,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c8);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(bits),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0xFF,
                    )),
                )),
                twobyte,
                GotoHint::None,
            );
            CodeStubAssembler::increment::<IntPtrT>(
                this as *mut CodeStubAssembler,
                var_cursor,
                (8 * size_of::<u16>()) as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor)),
                    TNode::<WordT>::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            bind!(this, second_loop);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_bits = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 0),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_bits as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            rt::object!(
                function_91,
                one_char_loop =
                    function_91::construct::<StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure<RawPtrT>>(
                        StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure::<RawPtrT> {
                            from: &raw mut from,
                            this_: this,
                            var_bits,
                            _of: std::marker::PhantomData
                        }
                    )
            );
            CodeStubAssembler::build_fast_loop_code_assembler_variable_typed_code_assembler_variable::<IntPtrT>(
                this as *mut CodeStubAssembler,
                &raw const vars,
                var_cursor,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_bits)),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0xFF,
                    )),
                )),
                twobyte,
                GotoHint::None,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode::<String>::from_t_node_seq_one_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<RawPtrT>::call(
                &raw const bail_if_source_transitioned,
            );
            Self::copy_string_characters::<RawPtrT>(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String>::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, twobyte);
            let result = TNode::<String>::from_t_node_seq_two_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<RawPtrT>::call(
                &raw const bail_if_source_transitioned,
            );
            Self::copy_string_characters::<RawPtrT>(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String>::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        }
        bind!(this, end);
        TypedCodeAssemblerVariable::<String>::value(var_result)
    }

    pub unsafe fn alloc_and_copy_string_characters_string(
        this: *mut Self,
        mut from: TNode<String>,
        mut tagged_source: TNode<String>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        mut if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode<String> {
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            one_byte_sequential = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            two_byte_sequential = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let bail_if_source_transitioned = StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<String> {
            this_: this,
            tagged_source: &raw mut tagged_source,
            if_bailout: &raw mut if_bailout,
            _of: std::marker::PhantomData,
        };
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            BranchHint::None,
        );
        // The subject string is a sequential one-byte string.
        bind!(this, one_byte_sequential);
        let result = TNode::<String>::from_t_node_seq_one_byte_string(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<String>::call(
            &raw const bail_if_source_transitioned,
        );
        Self::copy_string_characters::<String>(
            this,
            from,
            result,
            from_index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
            character_count,
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::ONE_BYTE_ENCODING,
        );
        TypedCodeAssemblerVariable::<String>::assign(var_result, result);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // The subject string is a sequential two-byte string.
        bind!(this, two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                this as *mut CodeStubAssembler,
                from_index,
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            let end_offset = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                start_offset,
                CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    character_count,
                    ElementsKind::UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base_code_assembler,
                end_offset,
                CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 8),
                    ElementsKind::UINT16_ELEMENTS,
                    0,
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(start_offset, &raw mut (*this).base.base_code_assembler)
            );
            let raw_from = CodeAssembler::reinterpret_cast::<RawPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::bitcast_tagged_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_string(from),
                )
                .to_node_ptr(),
            );
            rt::object!(
                first_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_cursor as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                second_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_cursor as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                twobyte = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(start_offset),
                    TNode::<WordT>::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            bind!(this, first_loop);
            let chunk = CodeAssembler::raw_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                raw_from,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
            );
            let c1 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
            ));
            let c2 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    2,
                )),
            ));
            let mut bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, c1, c2);
            let c3 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    4,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c3);
            let c4 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    6,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c4);
            let c5 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    8,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c5);
            let c6 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    10,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c6);
            let c7 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    12,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c7);
            let c8 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    14,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c8);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(bits),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0xFF,
                    )),
                )),
                twobyte,
                GotoHint::None,
            );
            CodeStubAssembler::increment::<IntPtrT>(
                this as *mut CodeStubAssembler,
                var_cursor,
                (8 * size_of::<u16>()) as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor)),
                    TNode::<WordT>::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            bind!(this, second_loop);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_bits = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 0),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_bits as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            rt::object!(
                function_91,
                one_char_loop =
                    function_91::construct::<StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure<String>>(
                        StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure::<String> {
                            from: &raw mut from,
                            this_: this,
                            var_bits,
                            _of: std::marker::PhantomData
                        }
                    )
            );
            CodeStubAssembler::build_fast_loop_code_assembler_variable_typed_code_assembler_variable::<IntPtrT>(
                this as *mut CodeStubAssembler,
                &raw const vars,
                var_cursor,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_bits)),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0xFF,
                    )),
                )),
                twobyte,
                GotoHint::None,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode::<String>::from_t_node_seq_one_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<String>::call(
                &raw const bail_if_source_transitioned,
            );
            Self::copy_string_characters::<String>(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String>::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, twobyte);
            let result = TNode::<String>::from_t_node_seq_two_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2::<String>::call(
                &raw const bail_if_source_transitioned,
            );
            Self::copy_string_characters::<String>(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::<String>::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        }
        bind!(this, end);
        TypedCodeAssemblerVariable::<String>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2<T> {
    pub this_: *mut StringBuiltinsAssembler,
    pub tagged_source: *mut TNode<String>,
    pub if_bailout: *mut *mut CodeAssemblerLabel,
    pub _of: std::marker::PhantomData<T>,
}

impl StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2<RawPtrT> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_external_string_map(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::load_map(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_string(*(*this).tagged_source),
                ),
            )),
            *(*this).if_bailout,
            GotoHint::None,
        );
    }
}

impl StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure_2<String> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_sequential_string(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(*(*this).tagged_source),
            )),
            *(*this).if_bailout,
            GotoHint::None,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure<T> {
    pub from: *mut TNode<T>,
    pub this_: *mut StringBuiltinsAssembler,
    pub var_bits: *mut TypedCodeAssemblerVariable<Uint32T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        let c = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset_uint16_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            (*(*this).from).to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(offset),
        ));
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            (*this).var_bits,
            CodeAssembler::word32_or_uint32_t(
                &raw mut (*(*this).this_).base.base_code_assembler,
                TypedCodeAssemblerVariable::<Uint32T>::value((*this).var_bits),
                c,
            ),
        );
    }
}

impl<T: Copy> builtins_array_gen::Call<TNode<IntPtrT>, ()>
    for StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure<T>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        StringBuiltinsAssemblerAllocAndCopyStringCharactersClosure::<T>::call(this, offset)
    }
}

impl StringBuiltinsAssembler {
    /// Return a new string object which holds a substring containing the range
    /// [from,to[ of string.
    /// TODO(v8:9880): Fix implementation to use UintPtrT arguments and drop
    /// IntPtrT version once all callers use UintPtrT version.
    /// TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn sub_string_int_ptr_t(
        this: *mut Self,
        string: TNode<String>,
        from: TNode<IntPtrT>,
        to: TNode<IntPtrT>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            to_direct = ToDirectStringAssembler::construct(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                string,
                FlagsFooEnum::new()
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let substr_length = CodeAssembler::int_ptr_sub(&raw mut (*this).base.base_code_assembler, to, from);
        let string_length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, string);
        // Begin dispatching based on substring length.

        rt::object!(
            original_string_or_invalid_length = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(substr_length),
                TNode::<WordT>::from_t_node_int_ptr_t(string_length),
            )),
            original_string_or_invalid_length,
            GotoHint::None,
        );
        // A real substring (substr_length < string_length).
        rt::object!(
            empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(substr_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            empty,
            GotoHint::None,
        );
        rt::object!(
            single_char = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(substr_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    1,
                )),
            )),
            single_char,
            GotoHint::None,
        );
        // Deal with different string types: update the index if necessary
        // and extract the underlying string.

        let direct_string = ToDirectStringAssembler::try_to_direct(to_direct, runtime);
        let offset = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            from,
            ToDirectStringAssembler::offset(to_direct),
        );
        let is_one_byte = ToDirectStringAssembler::is_one_byte(to_direct);
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        rt::object!(
            external_string = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        if FlagValues::STRING_SLICES.to_bool() {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Short slice.  Copy instead of slicing.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(substr_length),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        SlicedString::MIN_LENGTH as isize,
                    )),
                )),
                next,
                GotoHint::None,
            );
            // Allocate new sliced string.
            rt::object!(
                one_byte_slice = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                two_byte_slice = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_one_byte),
                one_byte_slice,
                two_byte_slice,
                BranchHint::None,
            );
            bind!(this, one_byte_slice);
            TypedCodeAssemblerVariable::<String>::assign(
                var_result,
                CodeStubAssembler::allocate_sliced_one_byte_string(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            substr_length,
                        )),
                    ),
                    direct_string,
                    CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, offset),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, two_byte_slice);
            TypedCodeAssemblerVariable::<String>::assign(
                var_result,
                CodeStubAssembler::allocate_sliced_two_byte_string(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            substr_length,
                        )),
                    ),
                    direct_string,
                    CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, offset),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, next);
        }
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(ToDirectStringAssembler::is_external(to_direct)),
            external_string,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            Self::alloc_and_copy_string_characters_string(
                this,
                direct_string,
                direct_string,
                is_one_byte,
                offset,
                substr_length,
                runtime,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // Handle external string.
        bind!(this, external_string);
        let fake_sequential_string = ToDirectStringAssembler::pointer_to_string(to_direct, runtime);
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            Self::alloc_and_copy_string_characters_raw_ptr_t(
                this,
                fake_sequential_string,
                direct_string,
                is_one_byte,
                offset,
                substr_length,
                runtime,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, empty);
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::empty_string_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // Substrings of length 1 are generated through CharCodeAt and FromCharCode.
        bind!(this, single_char);
        let char_code = CodeStubAssembler::string_char_code_at(
            this as *mut CodeStubAssembler,
            string,
            CodeAssembler::unsigned_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(from),
            ),
        );
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            CodeStubAssembler::string_from_single_char_code_uint16_t(this as *mut CodeStubAssembler, char_code),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, original_string_or_invalid_length);
        // Equal length - check if {from, to} == {0, str.length}.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(from),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            runtime,
            GotoHint::None,
        );
        // Return the original string (substr_length == string_length).
        TypedCodeAssemblerVariable::<String>::assign(var_result, string);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // Fall back to a runtime call.
        bind!(this, runtime);
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_t_node_t_node::<String, Smi, Smi>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringSubstring,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    string,
                    CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, from),
                    CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, to),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        TypedCodeAssemblerVariable::<String>::value(var_result)
    }
}
