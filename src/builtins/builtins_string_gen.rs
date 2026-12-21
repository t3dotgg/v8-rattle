// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string-gen.cc, src/builtins/builtins-string-gen.h

use crate::lib::source_location::source_location_impl;
use crate::src::builtins::builtins::Generate;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::INT64_SIZE;
use crate::src::objects::string::{SeqOneByteString, SlicedString, String};
use rt::{Place as _, Text as _, offset_of};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_regexp_gen::{RegExpBuiltinsAssembler, RegExpMatchAllAssembler};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1005_VALUE, SOURCE_LOCATION_IMPL_1020_VALUE, SOURCE_LOCATION_IMPL_1040_VALUE,
    SOURCE_LOCATION_IMPL_1050_VALUE, SOURCE_LOCATION_IMPL_1157_VALUE, SOURCE_LOCATION_IMPL_1220_VALUE,
    SOURCE_LOCATION_IMPL_1397_VALUE, SOURCE_LOCATION_IMPL_1400_VALUE, SOURCE_LOCATION_IMPL_1404_VALUE,
    SOURCE_LOCATION_IMPL_1409_VALUE, SOURCE_LOCATION_IMPL_1453_VALUE, SOURCE_LOCATION_IMPL_1480_VALUE,
    SOURCE_LOCATION_IMPL_1483_VALUE, SOURCE_LOCATION_IMPL_1500_VALUE, SOURCE_LOCATION_IMPL_1509_VALUE,
    SOURCE_LOCATION_IMPL_1529_VALUE, SOURCE_LOCATION_IMPL_1561_VALUE, SOURCE_LOCATION_IMPL_164_VALUE,
    SOURCE_LOCATION_IMPL_1659_VALUE, SOURCE_LOCATION_IMPL_1665_VALUE, SOURCE_LOCATION_IMPL_1694_VALUE,
    SOURCE_LOCATION_IMPL_1740_VALUE, SOURCE_LOCATION_IMPL_1756_VALUE, SOURCE_LOCATION_IMPL_1802_VALUE,
    SOURCE_LOCATION_IMPL_1888_VALUE, SOURCE_LOCATION_IMPL_189_VALUE, SOURCE_LOCATION_IMPL_1934_VALUE,
    SOURCE_LOCATION_IMPL_2059_VALUE, SOURCE_LOCATION_IMPL_212_VALUE, SOURCE_LOCATION_IMPL_26_VALUE,
    SOURCE_LOCATION_IMPL_283_VALUE, SOURCE_LOCATION_IMPL_314_VALUE, SOURCE_LOCATION_IMPL_377_VALUE,
    SOURCE_LOCATION_IMPL_399_VALUE, SOURCE_LOCATION_IMPL_443_VALUE, SOURCE_LOCATION_IMPL_449_VALUE,
    SOURCE_LOCATION_IMPL_552_VALUE, SOURCE_LOCATION_IMPL_703_VALUE, SOURCE_LOCATION_IMPL_726_VALUE,
    SOURCE_LOCATION_IMPL_750_VALUE, SOURCE_LOCATION_IMPL_755_VALUE, SOURCE_LOCATION_IMPL_832_VALUE,
    SOURCE_LOCATION_IMPL_900_VALUE, SOURCE_LOCATION_IMPL_947_VALUE, SOURCE_LOCATION_IMPL_950_VALUE,
    SOURCE_LOCATION_IMPL_957_VALUE,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, PrototypeCheckAssembler, ToDirectStringAssembler,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_34, ArrayIncludesHoleyDoublesDescriptorParameterIndices_35,
};
#[cfg(not(feature = "libv8.so"))]
use crate::instance_types;
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::HEAP_OBJECT_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Construct, __policy_func, __policy_storage, function, function_3, function_6};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, optional_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::make_pair;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_array_gen::Parameter;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{AllocationFlag, DescriptorIndexNameValue, IndexAdvanceMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_16, CompareNoContextDescriptorParameterIndices,
    StringAtAsStringDescriptorParameterIndices, StringEqualDescriptorParameterIndices,
    StringSubstringDescriptorParameterIndices,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_in_bytes, element_size_log2_of};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MachineTypeOf, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, PHI_MACHINE_REPRESENTATION_OF_STRING, RawPtrT, TNode, Uint16T, Uint32T,
    Uint64T, Uint8T, UintPtrT, Word32T, Word64T, WordT,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    BITS_PER_BYTE, BITS_PER_BYTE_LOG2, BranchHint, GotoHint, MAX_UINT16, MAX_UINT32, OBJECT_ALIGNMENT_MASK,
    TAGGED_SIZE, UnicodeEncoding,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::message_template::MessageTemplate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    MessageWithSourceLocation, TypedCodeAssemblerVariable, cast,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate_data_fields::IsolateFieldId;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::protectors::Protectors;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::FlagValues;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::Handle_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::instance_type::{
    IS_INDIRECT_STRING_MASK, IS_NOT_INTERNALIZED_MASK, SEQ_ONE_BYTE_STRING_TAG, SEQ_TWO_BYTE_STRING_TAG,
    STRING_ENCODING_MASK, STRING_REPRESENTATION_AND_ENCODING_MASK, STRING_REPRESENTATION_MASK, THIN_STRING_TAG_BIT,
    UNCACHED_EXTERNAL_STRING_MASK, kConsStringTag, kExternalStringTag, kInternalizedTag, kOneByteStringTag,
    kSeqStringTag, kThinStringTag, kTwoByteStringTag, kUncachedExternalStringTag,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::JSArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::{Name, Symbol};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{Object, WriteBarrierMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{
    ConsString, ExternalString, InternalizedString, SeqTwoByteString, StringEncoding, ThinString,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::ReadOnly;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Number, Union};
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::RootIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_property_cell_heap_object};

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringBuiltinsAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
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

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn sub_string(
        &self,
        string: TNode<String>,
        from: TNode<UintPtrT>,
        to: TNode<UintPtrT>,
    ) -> TNode<String> {
        self.sub_string_int_ptr_t(
            string,
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(from)),
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(to)),
        )
    }

    #[inline]
    pub unsafe fn smi_is_negative(&self, value: TNode<Smi>) -> TNode<BoolT> {
        self.smi_less_than(value, self.smi_constant_i32(0))
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringBuiltinsAssembler) { StringBuiltinsAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    pub unsafe fn direct_string_data(
        &self,
        string: TNode<String>,
        string_instance_type: TNode<Word32T>,
    ) -> TNode<RawPtrT> {
        // Compute the effective offset of the first character.
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_data = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_sequential =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_external =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_join = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                self.word32_and_2_word32_ts(
                    string_instance_type,
                    TNode::from_t_node_int32_t(self.int32_constant(STRING_REPRESENTATION_MASK as i32)),
                ),
                TNode::from_t_node_int32_t(self.int32_constant(kSeqStringTag as i32)),
            )),
            if_sequential,
            if_external,
            BranchHint::None,
        );
        self.bind(if_sequential);
        const {
            assert!(
                offset_of!(SeqOneByteString, flexible_array_member_data) as i32
                    == offset_of!(SeqTwoByteString, flexible_array_member_data) as i32
            )
        };
        var_data.assign(self.raw_ptr_add(
            self.reinterpret_cast::<RawPtrT>(
                self.bitcast_tagged_to_word(TNode::from_t_node_string(string)).to_node_ptr(),
            ),
            self.int_ptr_constant(SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize),
        ));
        self.goto(if_join);
        self.bind(if_external);
        var_data.assign(self.load_external_string_resource_data_ptr(cast!(self, string, String, ExternalString)));
        self.goto(if_join);
        self.bind(if_join);
        var_data.value()
    }

    pub unsafe fn call_search_string_raw<SubjectChar: Copy, PatternChar: Copy>(
        &self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT>
    where
        ExternalReference: SearchStringRaw<SubjectChar, PatternChar>,
    {
        let function_addr = self
            .external_constant(<ExternalReference as SearchStringRaw<SubjectChar, PatternChar>>::search_string_raw());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        let type_ptr = MachineType::Pointer();
        let type_intptr = MachineType::IntPtr();
        let result = self.unchecked_cast::<IntPtrT>(
            self.call_c_function_with_6_cargs::<RawPtrT, IntPtrT, RawPtrT, IntPtrT, IntPtrT>(
                function_addr.to_node_ptr(),
                optional_3::from_value_2(type_intptr),
                make_pair::<Ptr<MachineType>, Ptr<TNode<ExternalReference>>, _, _, _, _>(type_ptr, isolate_ptr),
                make_pair::<Ptr<MachineType>, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                    type_ptr,
                    subject_ptr,
                ),
                make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                    type_intptr,
                    subject_length,
                ),
                make_pair::<Ptr<MachineType>, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                    type_ptr, search_ptr,
                ),
                make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                    type_intptr,
                    search_length,
                ),
                make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                    type_intptr,
                    start_position,
                ),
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
        &self,
        mut from_string: TNode<T>,
        mut to_string: TNode<String>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        from_encoding: StringEncoding,
        to_encoding: StringEncoding,
    ) where
        T: CopyStringCharactersValue,
        __policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)>:
            Construct<CopyStringCharactersClosure<T>>,
    {
        // from_string could be either a String or a RawPtrT in the case we pass in
        // faked sequential strings when handling external subject strings.
        let from_one_byte = matches!(from_encoding, StringEncoding::ONE_BYTE_ENCODING);
        let to_one_byte = matches!(to_encoding, StringEncoding::ONE_BYTE_ENCODING);
        self.comment_i8(
            MessageWithSourceLocation::new(
                c"CopyStringCharacters ".p(),
                SourceLocation::current(source_location { __ptr: <T as CopyStringCharactersValue>::value().p() }),
            ),
            if from_one_byte {
                Ptr::new(rt::literal(b"ONE_BYTE_ENCODING\0"))
            } else {
                Ptr::new(rt::literal(b"TWO_BYTE_ENCODING\0"))
            },
            Ptr::new(rt::literal(b" -> \0")),
            if to_one_byte {
                Ptr::new(rt::literal(b"ONE_BYTE_ENCODING\0"))
            } else {
                Ptr::new(rt::literal(b"TWO_BYTE_ENCODING\0"))
            },
        );
        let from_kind: ElementsKind =
            if from_one_byte { ElementsKind::UINT8_ELEMENTS } else { ElementsKind::UINT16_ELEMENTS };
        let to_kind: ElementsKind =
            if to_one_byte { ElementsKind::UINT8_ELEMENTS } else { ElementsKind::UINT16_ELEMENTS };
        let header_size = SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG);
        let from_offset = self.element_offset_from_index::<IntPtrT>(from_index, from_kind, header_size);
        let to_offset = self.element_offset_from_index::<IntPtrT>(to_index, to_kind, header_size);
        let byte_count = self.element_offset_from_index::<IntPtrT>(character_count, from_kind, 0);
        let limit_offset = self.int_ptr_add(from_offset, byte_count);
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
            >(to_offset, self.base_code_assembler.p())
        );
        let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[current_to_offset.cast()]), self.zone());
        let mut to_index_constant: i32 = 0;
        let mut from_index_constant: i32 = 0;
        let mut index_same = from_encoding == to_encoding
            && (from_index.to_node_ptr() == to_index.to_node_ptr()
                || (self.try_to_int32_constant(TNode::from_t_node_int_ptr_t(from_index), from_index_constant.p())
                    && self.try_to_int32_constant(TNode::from_t_node_int_ptr_t(to_index), to_index_constant.p())
                    && from_index_constant == to_index_constant));
        rt::object!(
            function<*const __policy_storage, *mut TNode<IntPtrT>>,
            t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<CopyStringCharactersClosure<T>>(
                CopyStringCharactersClosure::<T> {
                    type_: type_.p(),
                    from_string: from_string.p(),
                    this_: self.p(),
                    rep: rep.p(),
                    to_string: to_string.p(),
                    index_same: index_same.p(),
                    current_to_offset,
                    to_increment: to_increment.p(),
                    _of: PhantomData
                }
            )
        );
        self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(vars.p(), from_offset, limit_offset, t, from_increment, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
    }
}

pub trait SearchStringRaw<SubjectChar, PatternChar>: Sized {
    unsafe fn search_string_raw() -> ExternalReference;
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    /// Torque wrapper methods for call_search_string_raw for each combination of
    /// search and subject character widths (char8/char16). This is a workaround
    /// for Torque's current lack of support for extern macros with generics.
    pub unsafe fn search_one_byte_string_in_two_byte_string(
        &self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        self.call_search_string_raw::<u16, u8>(subject_ptr, subject_length, search_ptr, search_length, start_position)
    }

    pub unsafe fn search_one_byte_string_in_one_byte_string(
        &self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        self.call_search_string_raw::<u8, u8>(subject_ptr, subject_length, search_ptr, search_length, start_position)
    }

    pub unsafe fn search_two_byte_string_in_two_byte_string(
        &self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        self.call_search_string_raw::<u16, u16>(subject_ptr, subject_length, search_ptr, search_length, start_position)
    }

    pub unsafe fn search_two_byte_string_in_one_byte_string(
        &self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        search_length: TNode<IntPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        self.call_search_string_raw::<u8, u16>(subject_ptr, subject_length, search_ptr, search_length, start_position)
    }

    pub unsafe fn search_one_byte_in_one_byte_string(
        &self,
        subject_ptr: TNode<RawPtrT>,
        subject_length: TNode<IntPtrT>,
        search_ptr: TNode<RawPtrT>,
        start_position: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        let subject_start_ptr = self.raw_ptr_add(subject_ptr, start_position);
        let search_byte = self.change_int32_to_int_ptr(TNode::from_t_node_uint8_t(
            self.load::<Uint8T, MachineTypeOf<Uint8T>>(search_ptr.to_node_ptr()),
        ));
        let search_length =
            self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_sub(subject_length, start_position)));
        let memchr = self.external_constant(ExternalReference::libc_memchr_function());
        let result_address =
            self.unchecked_cast::<RawPtrT>(self.call_c_function_with_3_cargs::<RawPtrT, IntPtrT, UintPtrT>(
                memchr.to_node_ptr(),
                optional_3::from_value(MachineType::Pointer()),
                make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                    MachineType::Pointer(),
                    subject_start_ptr,
                ),
                make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                    MachineType::IntPtr(),
                    search_byte,
                ),
                make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                    MachineType::UintPtr(),
                    search_length,
                ),
            ));
        self.select::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            self.word_equal(
                TNode::<WordT>::from_t_node_raw_ptr_t(result_address),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            ),
            Ptr::to(&mut rt::scoped::<function_3<TNode<IntPtrT>>>(rt::function!(move || self.int_ptr_constant(-1))).0),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<IntPtrT>>>(rt::function!(move || self
                    .int_ptr_add(self.raw_ptr_sub_raw_ptr_t(result_address, subject_start_ptr), start_position)))
                .0,
            ),
            BranchHint::None,
        )
    }

    pub unsafe fn generate_string_equal(&self, left: TNode<String>, right: TNode<String>, length: TNode<IntPtrT>) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_left = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(left, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_right = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(right, self.base_code_assembler.p())
        );
        rt::object!(
            if_equal = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notequal =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_indirect = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            start = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_left.cast(), var_right.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        self.goto(start);
        self.bind(start);
        let lhs = var_left.value();
        let rhs = var_right.value();
        let lhs_instance_type = self.load_instance_type(TNode::from_t_node_string(lhs));
        let rhs_instance_type = self.load_instance_type(TNode::from_t_node_string(rhs));
        self.string_equal_core(
            lhs,
            TNode::from_t_node_uint16_t(lhs_instance_type),
            rhs,
            TNode::from_t_node_uint16_t(rhs_instance_type),
            length,
            if_equal,
            if_notequal,
            if_indirect,
        );
        self.bind(if_indirect);
        {
            rt::object!(
                restart = CodeAssemblerLabel::construct_with_vars(
                    self.base_code_assembler.p(),
                    initializer_list::of(&[var_left.cast(), var_right.cast()]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Try to unwrap indirect strings, restart the above attempt on success.
            self.maybe_deref_indirect_strings(
                var_left,
                TNode::from_t_node_uint16_t(lhs_instance_type),
                var_right,
                TNode::from_t_node_uint16_t(rhs_instance_type),
                restart,
            );
            self.tail_call_runtime_with_2_args_2::<String, String>(
                FunctionId::StringEqual,
                TNode::from_t_node_smi(self.no_context_constant()),
                lhs,
                rhs,
            );
            self.bind(restart);
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_string(var_left.value()),
                    TNode::from_t_node_string(var_right.value()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_212_VALUE.p() }),
                )),
                if_equal,
                GotoHint::None,
            );
            self.goto(start);
        }
        self.bind(if_equal);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_notequal);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    pub unsafe fn string_equal_core(
        &self,
        lhs: TNode<String>,
        lhs_instance_type: TNode<Word32T>,
        rhs: TNode<String>,
        rhs_instance_type: TNode<Word32T>,
        length: TNode<IntPtrT>,
        if_equal: Ptr<CodeAssemblerLabel>,
        if_not_equal: Ptr<CodeAssemblerLabel>,
        if_indirect: Ptr<CodeAssemblerLabel>,
    ) {
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = self.word32_or_word32_t(
            lhs_instance_type,
            self.word32_shl_word32_t(rhs_instance_type, TNode::from_t_node_int32_t(self.int32_constant(8))),
        );
        // Check if both {lhs} and {rhs} are internalized. Since we already know
        // that they're not the same object, they're not equal in that case.
        let both_internalized_mask = (IS_NOT_INTERNALIZED_MASK | (IS_NOT_INTERNALIZED_MASK << 8)) as i32;
        let both_internalized_tag = (kInternalizedTag | (kInternalizedTag << 8)) as i32;
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                self.word32_and_2_word32_ts(
                    both_instance_types,
                    TNode::from_t_node_int32_t(self.int32_constant(both_internalized_mask)),
                ),
                TNode::from_t_node_int32_t(self.int32_constant(both_internalized_tag)),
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
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                self.word32_and_2_word32_ts(
                    both_instance_types,
                    TNode::from_t_node_int32_t(self.int32_constant(both_direct_string_mask)),
                ),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_indirect,
            GotoHint::None,
        );
        rt::object!(
            if_skip_fast_case =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast_case =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_oneonebytestring =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_twotwobytestring =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_onetwobytestring =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_twoonebytestring =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Dispatch based on the {lhs} and {rhs} string encoding.
        let both_string_encoding_mask = (STRING_ENCODING_MASK | (STRING_ENCODING_MASK << 8)) as i32;
        let both_external_string_tag = kExternalStringTag as i32 | ((kExternalStringTag as i32) << 8);
        let one_one_byte_string_tag = (kOneByteStringTag | (kOneByteStringTag << 8)) as i32;
        let two_two_byte_string_tag = (kTwoByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let one_two_byte_string_tag = (kOneByteStringTag | (kTwoByteStringTag << 8)) as i32;
        let masked_instance_types = self.word32_and_2_word32_ts(
            both_instance_types,
            TNode::from_t_node_int32_t(self.int32_constant(both_string_encoding_mask)),
        );
        let both_are_one_byte = TNode::<Word32T>::from_t_node(self.word32_equal_word32_t(
            masked_instance_types,
            TNode::from_t_node_int32_t(self.int32_constant(one_one_byte_string_tag)),
        ));
        let both_are_two_byte = TNode::<Word32T>::from_t_node(self.word32_equal_word32_t(
            masked_instance_types,
            TNode::from_t_node_int32_t(self.int32_constant(two_two_byte_string_tag)),
        ));
        // If both strings are not external we know that their payload length is
        // kTagged sized. When they have the same type we can compare in chunks. The
        // padding bytes are set to zero.
        self.goto_if(
            TNode::<IntegralT>::from_t_node_word32_t(self.word32_and_2_word32_ts(
                both_instance_types,
                TNode::from_t_node_int32_t(self.int32_constant(both_external_string_tag)),
            )),
            if_skip_fast_case,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            byte_length = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(length, self.base_code_assembler.p())
        );
        self.goto_if(TNode::<IntegralT>::from_t_node_word32_t(both_are_one_byte), if_fast_case, GotoHint::None);
        byte_length.assign(self.word_shl(byte_length.value(), TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1))));
        self.branch_integral_t(
            TNode::<IntegralT>::from_t_node_word32_t(both_are_two_byte),
            if_fast_case,
            if_skip_fast_case,
            BranchHint::None,
        );
        self.bind(if_fast_case);
        self.string_equal_fast_loop(
            lhs,
            lhs_instance_type,
            rhs,
            rhs_instance_type,
            byte_length.value(),
            if_equal,
            if_not_equal,
        );
        self.bind(if_skip_fast_case);
        self.goto_if(TNode::<IntegralT>::from_t_node_word32_t(both_are_one_byte), if_oneonebytestring, GotoHint::None);
        self.goto_if(TNode::<IntegralT>::from_t_node_word32_t(both_are_two_byte), if_twotwobytestring, GotoHint::None);
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                masked_instance_types,
                TNode::from_t_node_int32_t(self.int32_constant(one_two_byte_string_tag)),
            )),
            if_onetwobytestring,
            if_twoonebytestring,
            BranchHint::None,
        );
        self.bind(if_oneonebytestring);
        self.string_equal_loop(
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
        self.bind(if_twotwobytestring);
        self.string_equal_loop(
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
        self.bind(if_onetwobytestring);
        self.string_equal_loop(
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
        self.bind(if_twoonebytestring);
        self.string_equal_loop(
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
        &self,
        lhs: TNode<String>,
        lhs_instance_type: TNode<Word32T>,
        rhs: TNode<String>,
        rhs_instance_type: TNode<Word32T>,
        byte_length: TNode<IntPtrT>,
        if_equal: Ptr<CodeAssemblerLabel>,
        if_not_equal: Ptr<CodeAssemblerLabel>,
    ) {
        let lhs_data = self.direct_string_data(lhs, lhs_instance_type);
        let rhs_data = self.direct_string_data(rhs, rhs_instance_type);
        let chunk = TAGGED_SIZE;
        // Round up the byte_length to `ceiling(length / kChunk) * kChunk`
        let rounded_up_len = self.unchecked_cast_t_node::<IntPtrT, WordT>(self.word_and_word_t(
            self.unchecked_cast_t_node::<WordT, IntPtrT>(
                self.int_ptr_add(byte_length, self.int_ptr_constant((chunk - 1) as isize)),
            ),
            self.unchecked_cast_t_node::<WordT, IntPtrT>(self.int_ptr_constant(!(chunk - 1) as isize)),
        ));
        let lhs_end = self.raw_ptr_add(lhs_data, rounded_up_len);
        // Compare strings in chunks of either 4 or 8 bytes, depending on the
        // alignment of allocations.
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            rhs_ptr = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(rhs_data, self.base_code_assembler.p())
        );
        let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[rhs_ptr.cast()]), self.zone());
        if chunk == element_size_in_bytes(MachineRepresentation::Word64) {
            self.build_fast_loop_code_assembler_variable_list::<RawPtrT, { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 }>(vars.p(), lhs_data, lhs_end, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(move |lhs_ptr: *mut TNode<RawPtrT>| {
                let lhs_ptr = *lhs_ptr;
                let lhs_value = TNode::<Word64T>::from_t_node_uint64_t(self.load::<Uint64T, MachineTypeOf<Uint64T>>(lhs_ptr.to_node_ptr()));
                let rhs_value = TNode::<Word64T>::from_t_node_uint64_t(self.load::<Uint64T, MachineTypeOf<Uint64T>>(rhs_ptr.value().to_node_ptr()));
                self.goto_if(TNode::from_t_node(self.word64_not_equal(lhs_value, rhs_value)), if_not_equal, GotoHint::None);
                // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
                // advanced along loop's {var_index}.
                self.increment::<RawPtrT>(rhs_ptr, chunk);
            })).0), chunk, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
        } else {
            self.build_fast_loop_code_assembler_variable_list::<RawPtrT, { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 }>(vars.p(), lhs_data, lhs_end, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(move |lhs_ptr: *mut TNode<RawPtrT>| {
                let lhs_ptr = *lhs_ptr;
                let lhs_value = TNode::<Word32T>::from_t_node_uint32_t(self.load::<Uint32T, MachineTypeOf<Uint32T>>(lhs_ptr.to_node_ptr()));
                let rhs_value = TNode::<Word32T>::from_t_node_uint32_t(self.load::<Uint32T, MachineTypeOf<Uint32T>>(rhs_ptr.value().to_node_ptr()));
                self.goto_if(TNode::from_t_node(self.word32_not_equal(lhs_value, rhs_value)), if_not_equal, GotoHint::None);
                // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
                // advanced along loop's {var_index}.
                self.increment::<RawPtrT>(rhs_ptr, chunk);
            })).0), chunk, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
        }
        self.goto(if_equal);
    }

    pub unsafe fn string_equal_loop(
        &self,
        lhs: TNode<String>,
        lhs_instance_type: TNode<Word32T>,
        lhs_type: MachineType,
        rhs: TNode<String>,
        rhs_instance_type: TNode<Word32T>,
        rhs_type: MachineType,
        length: TNode<IntPtrT>,
        if_equal: Ptr<CodeAssemblerLabel>,
        if_not_equal: Ptr<CodeAssemblerLabel>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"StringEqual_Loop".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_449_VALUE.p() }),
        ));
        // Compute the effective offset of the first character.
        let lhs_data = self.direct_string_data(lhs, lhs_instance_type);
        let rhs_data = self.direct_string_data(rhs, rhs_instance_type);
        let lhs_end = self.raw_ptr_add(
            lhs_data,
            self.word_shl(
                length,
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_constant(element_size_log2_of(lhs_type.representation()) as isize),
                ),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            rhs_ptr = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(rhs_data, self.base_code_assembler.p())
        );
        let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[rhs_ptr.cast()]), self.zone());
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        self.build_fast_loop_code_assembler_variable_list::<RawPtrT, { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 }>(vars.p(), lhs_data, lhs_end, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(move |lhs_ptr: *mut TNode<RawPtrT>| {
            let lhs_ptr = *lhs_ptr;
            let lhs_value = self.unchecked_cast::<Word32T>(self.load_machine_type(lhs_type, lhs_ptr.to_node_ptr()));
            let rhs_value = self.unchecked_cast::<Word32T>(self.load_machine_type(rhs_type, rhs_ptr.value().to_node_ptr()));
            // Check if the characters match.
            self.goto_if(TNode::from_t_node(self.word32_not_equal(lhs_value, rhs_value)), if_not_equal, GotoHint::None);
            // Advance {rhs_ptr} to next characters. {lhs_ptr} will be
            // advanced along loop's {var_index}.
            self.increment::<RawPtrT>(rhs_ptr, element_size_in_bytes(rhs_type.representation()));
        })).0), element_size_in_bytes(lhs_type.representation()), CodeStubAssembler::NO_LOOP_UNROLLING, IndexAdvanceMode::Post);
        // All characters are checked and no difference was found, so the strings
        // are equal.
        self.goto(if_equal);
    }

    pub unsafe fn string_from_single_utf16_encoded_code_point(&self, codepoint: TNode<Int32T>) -> TNode<String> {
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
            if_isword16 =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_isword32 =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.uint32_less_than(
                TNode::from_t_node_int32_t(codepoint),
                TNode::from_t_node_int32_t(self.int32_constant(0x10000)),
            )),
            if_isword16,
            if_isword32,
            BranchHint::None,
        );
        self.bind(if_isword16);
        var_result.assign(
            self.string_from_single_char_code_uint16_t(self.unchecked_cast_t_node::<Uint16T, Int32T>(codepoint)),
        );
        self.goto(return_result);
        self.bind(if_isword32);
        let value = self.allocate_seq_two_byte_string(
            2,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.store_no_write_barrier_with_value(
            MachineRepresentation::Word32,
            value.to_node_ptr(),
            self.int_ptr_constant(SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize)
                .to_node_ptr(),
            codepoint.to_node_ptr(),
        );
        var_result.assign(value);
        self.goto(return_result);
        self.bind(return_result);
        var_result.value()
    }

    pub unsafe fn allocate_cons_string(
        &self,
        length: TNode<Uint32T>,
        left: TNode<String>,
        right: TNode<String>,
    ) -> TNode<String> {
        // Added string can be a cons string.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Allocating ConsString".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1802_VALUE.p() }),
        ));
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            first = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(left, self.base_code_assembler.p())
        );
        let left_instance_type =
            TNode::<Int32T>::from_t_node_uint16_t(self.load_instance_type(TNode::from_t_node_string(left)));
        rt::object!(
            handle_right =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(
                self.is_set_word32_with_mask(TNode::from_t_node_int32_t(left_instance_type), THIN_STRING_TAG_BIT),
            ),
            handle_right,
            GotoHint::None,
        );
        first.assign(self.load_object_field_as::<String, MachineTypeOf_2<String>>(
            TNode::from_t_node_string(left),
            offset_of!(ThinString, actual) as i32,
        ));
        self.goto(handle_right);
        self.bind(handle_right);
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            second = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(right, self.base_code_assembler.p())
        );
        let right_instance_type =
            TNode::<Int32T>::from_t_node_uint16_t(self.load_instance_type(TNode::from_t_node_string(right)));
        rt::object!(
            allocate = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(
                self.is_set_word32_with_mask(TNode::from_t_node_int32_t(right_instance_type), THIN_STRING_TAG_BIT),
            ),
            allocate,
            GotoHint::None,
        );
        second.assign(self.load_object_field_as::<String, MachineTypeOf_2<String>>(
            TNode::from_t_node_string(right),
            offset_of!(ThinString, actual) as i32,
        ));
        self.goto(allocate);
        self.bind(allocate);
        // Determine the resulting ConsString map to use depending on whether
        // any of {left} or {right} has two byte encoding.
        const { assert!(kOneByteStringTag != 0) };
        const { assert!(kTwoByteStringTag == 0) };
        let combined_instance_type = self.word32_and(left_instance_type, right_instance_type);
        let result_map: TNode<Map> = {
            let a =
                self.is_set_word32_with_mask(TNode::from_t_node_int32_t(combined_instance_type), STRING_ENCODING_MASK);
            rt::temp!(t, function_3<TNode<Object>>);
            t.p().construct(AllocateConsStringClosure { this_: self.p() });
            let a_2 = t.live();
            rt::temp!(t_2, function_3<TNode<Object>>);
            t_2.p().construct(AllocateConsStringClosure_2 { this_: self.p() });
            self.cast_t_node::<Object>(
                self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                    a,
                    a_2,
                    t_2.live(),
                    BranchHint::None,
                ),
                Ptr::new(rt::EMPTY.as_ptr()),
            )
            .to_t_node::<Map>()
        };
        let result = self.allocate_in_new_space_i32(
            size_of::<ConsString>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.store_map_no_write_barrier_map(result, result_map);
        self.store_object_field_no_write_barrier_i32::<Uint32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            result,
            offset_of!(ConsString, base.length) as i32,
            length,
        );
        self.store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            result,
            offset_of!(ConsString, base.base.raw_hash_field) as i32,
            self.int32_constant(Name::EMPTY_HASH_FIELD),
        );
        self.store_object_field_no_write_barrier_i32::<String, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            result,
            offset_of!(ConsString, first) as i32,
            first.value(),
        );
        self.store_object_field_no_write_barrier_i32::<String, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            result,
            offset_of!(ConsString, second) as i32,
            second.value(),
        );
        cast!(self, result, HeapObject, String)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateConsStringClosure {
    pub this_: Ptr<StringBuiltinsAssembler>,
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateConsStringClosure_2 {
    pub this_: Ptr<StringBuiltinsAssembler>,
}

#[cfg(feature = "builtins")]
impl AllocateConsStringClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<Map>> { self.this_.cons_two_byte_string_map_constant() }
}

#[cfg(feature = "builtins")]
impl AllocateConsStringClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<Map>> { self.this_.cons_one_byte_string_map_constant() }
}

// Strings with a few characters of one byte are what most programs cut out of
// others. Here they are read, made and parsed in registers, without a loop.
// That needs loads of 8 bytes from any address, and the first character in the
// lowest byte.

pub const SHORT_STRINGS_IN_REGISTERS: bool = true;

pub const MAX_SHORT_STRING_LENGTH: i32 = (SlicedString::MIN_LENGTH - 1) as i32;

const _: () = assert!(MAX_SHORT_STRING_LENGTH <= 2 * INT64_SIZE);

pub const CHARACTERS_OFFSET: i32 = offset_of!(SeqOneByteString, flexible_array_member_data) as i32;

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    /// The up to 8 characters in front of {end} of a sequential one-byte string,
    /// the first one in the lowest byte. {unused_bits} are the bits of a word that
    /// are left; they are zero.
    pub unsafe fn load_short_string_characters(
        &self,
        string: TNode<String>,
        end: TNode<IntPtrT>,
        unused_bits: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        // In front of the characters is the head of the string, so this reads nothing
        // of another object, as it would if it began with the first character.
        const { assert!(CHARACTERS_OFFSET >= INT64_SIZE) };
        let word =
            self.load_with_offset::<UintPtrT, MachineTypeOf<UintPtrT>>(
                string.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_add(
                    end,
                    self.int_ptr_constant((CHARACTERS_OFFSET - HEAP_OBJECT_TAG - INT64_SIZE) as isize),
                )),
            );
        self.unsigned_word_t(TNode::from_t_node_uint_ptr_t(self.word_shr(
            word,
            TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_int32_t(unused_bits))),
        )))
    }

    /// The number that a string of up to 8 decimal digits stands for. Jumps to
    /// {if_no_number} if the first character shows that no number begins there.
    /// Everything else is {if_other}.
    pub unsafe fn short_decimal_to_smi(
        &self,
        string: TNode<String>,
        if_no_number: Ptr<CodeAssemblerLabel>,
        if_other: Ptr<CodeAssemblerLabel>,
    ) -> TNode<Smi> {
        if !SHORT_STRINGS_IN_REGISTERS {
            self.goto_if(TNode::from_t_node(self.int32_true_constant()), if_other, GotoHint::None);
            return self.smi_constant_i32(0);
        }
        self.goto_if_not(
            TNode::from_t_node(self.is_seq_one_byte_string_instance_type(TNode::from_t_node_uint16_t(
                self.load_instance_type(TNode::from_t_node_string(string)),
            ))),
            if_other,
            GotoHint::None,
        );
        let length = self.load_string_length_as_word32(string);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_uint32_t(self.uint32_constant(0)),
            )),
            if_other,
            GotoHint::None,
        );
        rt::object!(
            first_character =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.uint32_greater_than(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_uint32_t(self.uint32_constant(INT64_SIZE as u32)),
            )),
            first_character,
            GotoHint::None,
        );
        // The digits as numbers, the last one in the highest byte, and zeros in front
        // of the first one.
        let each_byte = move |value: usize| self.uint_ptr_constant(value.wrapping_mul(0x0101010101010101));
        let unused_bits = self.int32_sub(
            self.int32_constant(INT64_SIZE * BITS_PER_BYTE),
            self.word32_shl(self.signed(TNode::from_t_node_uint32_t(length)), self.int32_constant(BITS_PER_BYTE_LOG2)),
        );
        let characters = self.load_short_string_characters(
            string,
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_uint32_t(length)),
            )),
            unused_bits,
        );
        let zeros = self.unsigned_word_t(TNode::from_t_node_uint_ptr_t(self.word_shr(
            each_byte(b'0' as usize),
            TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_int32_t(unused_bits))),
        )));
        let digits = self.unsigned_word_t(TNode::from_t_node_uint_ptr_t(self.word_shl_uint_ptr_t(
            self.uint_ptr_sub(characters, zeros),
            TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_int32_t(unused_bits))),
        )));
        // The highest bit of a byte shows that it is more than 9, or was less than 0.
        let no_digits = self.word_and_word_t(
            self.word_or_word_t(
                TNode::from_t_node_uint_ptr_t(digits),
                TNode::from_t_node_uint_ptr_t(self.uint_ptr_add(digits, each_byte((0x80i32 - 10) as usize))),
            ),
            TNode::from_t_node_uint_ptr_t(each_byte(0x80)),
        );
        self.goto_if_not(
            TNode::from_t_node(self.word_equal(no_digits, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)))),
            first_character,
            GotoHint::None,
        );
        // Pairs of digits in every other byte, then two and two of these at once.
        let each_pair = self.uint_ptr_constant(0x000000ff000000ff);
        let factors = move |low: usize, high: usize| self.int_ptr_constant((low | (high << 32)) as isize);
        let pairs = self.int_ptr_add(
            self.int_ptr_mul(self.signed_word_t(TNode::from_t_node_uint_ptr_t(digits)), self.int_ptr_constant(10)),
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.word_shr(digits, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(8))),
            )),
        );
        let first_and_third = self.signed_word_t(
            self.word_and_word_t(TNode::from_t_node_int_ptr_t(pairs), TNode::from_t_node_uint_ptr_t(each_pair)),
        );
        let second_and_fourth = self.signed_word_t(self.word_and_word_t(
            self.word_shr_word_t(
                TNode::from_t_node_int_ptr_t(pairs),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(16)),
            ),
            TNode::from_t_node_uint_ptr_t(each_pair),
        ));
        let sum = self.int_ptr_add(
            self.int_ptr_mul(first_and_third, factors(100, 1_000_000)),
            self.int_ptr_mul(second_and_fourth, factors(1, 10_000)),
        );
        const { assert!(Smi::MAX_VALUE > 99_999_999) };
        let result = self.smi_from_uint32(self.unsigned(TNode::from_t_node_int32_t(self.truncate_word_to_int32(
            self.word_shr_word_t(
                TNode::from_t_node_int_ptr_t(sum),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(32)),
            ),
        ))));
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(done);
        // White space, signs and the point are in front of the digits in ASCII, or
        // behind ASCII.
        self.bind(first_character);
        self.branch_integral_t(
            TNode::from_t_node(self.uint32_less_than(
                TNode::from_t_node_uint32_t(self.unsigned(TNode::from_t_node_int32_t(self.int32_sub(
                    TNode::from_t_node_uint8_t(
                        self.load_object_field_as_2::<Uint8T>(TNode::from_t_node_string(string), CHARACTERS_OFFSET),
                    ),
                    self.int32_constant(b'9' as i32 + 1),
                )))),
                TNode::from_t_node_uint32_t(self.uint32_constant((0x80 - (b'9' as i32 + 1)) as u32)),
            )),
            if_no_number,
            if_other,
            BranchHint::None,
        );
        self.bind(done);
        result
    }

    /// A sequential one-byte string of at most 12 characters. Never calls the
    /// runtime.
    pub unsafe fn allocate_short_one_byte_string(
        &self,
        length: TNode<Uint32T>,
        first_characters: TNode<UintPtrT>,
        last_characters: TNode<UintPtrT>,
        if_full: Ptr<CodeAssemblerLabel>,
    ) -> TNode<String> {
        // The size depends on the length, but the stores need room for the longest.
        // What they write behind the string is free.
        let top_address = self.isolate_field(IsolateFieldId::NewAllocationInfoTop);
        let top = self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(top_address.to_node_ptr());
        let limit = self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(
            self.isolate_field(IsolateFieldId::NewAllocationInfoLimit).to_node_ptr(),
        );
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_add(top, self.int_ptr_constant((CHARACTERS_OFFSET + 2 * INT64_SIZE) as isize)),
                ),
                TNode::from_t_node_int_ptr_t(limit),
            )),
            if_full,
            GotoHint::None,
        );
        let size = self.signed_word_t(TNode::from_t_node_int_ptr_t(self.word_and(
            self.int_ptr_add(
                self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                    self.change_uint32_to_word(TNode::from_t_node_uint32_t(length)),
                )),
                self.int_ptr_constant(CHARACTERS_OFFSET as isize + OBJECT_ALIGNMENT_MASK),
            ),
            self.int_ptr_constant(!OBJECT_ALIGNMENT_MASK),
        )));
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            top_address.to_node_ptr(),
            self.int_ptr_add(top, self.align_to_allocation_alignment(size)).to_node_ptr(),
        );
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            self.store_no_write_barrier(
                MachineType::PointerRepresentation(),
                self.isolate_field(IsolateFieldId::LastYoungAllocation).to_node_ptr(),
                top.to_node_ptr(),
            );
        }
        let result = self.unchecked_cast_t_node::<String, Object>(self.bitcast_word_to_tagged(
            TNode::from_t_node_int_ptr_t(self.int_ptr_add(top, self.int_ptr_constant(HEAP_OBJECT_TAG as isize))),
        ));
        self.store_map_no_write_barrier(TNode::from_t_node_string(result), RootIndex::SeqOneByteStringMap);
        self.store_object_field_no_write_barrier_i32::<Uint32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            TNode::from_t_node_string(result),
            offset_of!(String, base.raw_hash_field) as i32,
            self.uint32_constant(Name::EMPTY_HASH_FIELD as u32),
        );
        self.store_object_field_no_write_barrier_i32::<Uint32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            TNode::from_t_node_string(result),
            offset_of!(String, length) as i32,
            length,
        );
        // This writes the zeros behind the last character, too, on which comparisons
        // rely.
        self.store_object_field_no_write_barrier_i32::<UintPtrT, { tnode::MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            TNode::from_t_node_string(result),
            CHARACTERS_OFFSET,
            first_characters,
        );
        self.store_object_field_no_write_barrier_i32::<UintPtrT, { tnode::MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            TNode::from_t_node_string(result),
            CHARACTERS_OFFSET + INT64_SIZE,
            last_characters,
        );
        result
    }

    pub unsafe fn string_add(
        &self,
        context: TNode<Union<Smi, Context>>,
        left: TNode<String>,
        right: TNode<String>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            result = TypedCodeAssemblerVariable::<String>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            check_right =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            cons = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                result.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let left_length = self.load_string_length_as_word32(left);
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(left_length),
                TNode::from_t_node_uint32_t(self.uint32_constant(0)),
            )),
            check_right,
            GotoHint::Label,
        );
        result.assign(right);
        self.goto(done);
        self.bind(check_right);
        let right_length = self.load_string_length_as_word32(right);
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(right_length),
                TNode::from_t_node_uint32_t(self.uint32_constant(0)),
            )),
            cons,
            GotoHint::Label,
        );
        result.assign(left);
        self.goto(done);
        self.bind(cons);
        {
            let new_length = self.uint32_add(left_length, right_length);
            // If new length is greater than String::MAX_LENGTH, goto runtime to
            // throw. Note: we also need to invalidate the string length protector, so
            // can't just throw here directly.
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(new_length),
                    TNode::from_t_node_uint32_t(self.uint32_constant(String::MAX_LENGTH)),
                )),
                runtime,
                GotoHint::Fallthrough,
            );
            rt::object!(
                TypedCodeAssemblerVariable<String>,
                var_left = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
                >(left, self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<String>,
                var_right = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
                >(right, self.base_code_assembler.p())
            );
            rt::object!(
                non_cons = CodeAssemblerLabel::construct_with_vars(
                    self.base_code_assembler.p(),
                    initializer_list::of(&[var_left.cast(), var_right.cast()]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if(
                TNode::from_t_node(self.uint32_less_than(
                    TNode::from_t_node_uint32_t(new_length),
                    TNode::from_t_node_uint32_t(self.uint32_constant(ConsString::MIN_LENGTH)),
                )),
                non_cons,
                GotoHint::None,
            );
            result.assign(self.allocate_cons_string(new_length, var_left.value(), var_right.value()));
            self.goto(done);
            self.bind(non_cons);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"Full string concatenate".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1659_VALUE.p() }),
            ));
            let left_instance_type = TNode::<Int32T>::from_t_node_uint16_t(
                self.load_instance_type(TNode::from_t_node_string(var_left.value())),
            );
            let right_instance_type = TNode::<Int32T>::from_t_node_uint16_t(
                self.load_instance_type(TNode::from_t_node_string(var_right.value())),
            );
            // Check if both strings are sequential.
            const { assert!(kSeqStringTag as i32 == 0) };
            self.goto_if(
                TNode::from_t_node(self.is_set_word32_with_mask(
                    TNode::from_t_node_int32_t(self.word32_or(left_instance_type, right_instance_type)),
                    STRING_REPRESENTATION_MASK,
                )),
                slow,
                GotoHint::None,
            );
            let word_left_length = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_uint32_t(left_length)),
            ));
            let word_right_length = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_uint32_t(right_length)),
            ));
            // Allocating the result string below may trigger a GC that internalizes
            // {var_left} or {var_right} in place, turning a sequential string into a
            // ThinString. The copies below read them with their (now stale) sequential
            // layout, so re-check after the allocation and fall back to the runtime
            // (which handles any representation) if either transitioned. {result} is
            // only committed once the check passes, so the bailout leaves it unbound
            // like the other paths to {runtime}.
            let bail_if_not_sequential = move || {
                self.goto_if_not(
                    TNode::from_t_node(self.is_sequential_string(TNode::from_t_node_string(var_left.value()))),
                    runtime,
                    GotoHint::None,
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_sequential_string(TNode::from_t_node_string(var_right.value()))),
                    runtime,
                    GotoHint::None,
                );
            };
            rt::object!(
                two_byte =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            const { assert!(kTwoByteStringTag == 0) };
            self.goto_if(
                TNode::from_t_node(self.is_not_set_word32(
                    TNode::from_t_node_int32_t(self.word32_and(left_instance_type, right_instance_type)),
                    STRING_ENCODING_MASK,
                )),
                two_byte,
                GotoHint::None,
            );
            // One-byte sequential string case
            let one_byte_result = TNode::<String>::from_t_node_seq_one_byte_string(
                self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqOneByteString(new_length),
            );
            bail_if_not_sequential();
            result.assign(one_byte_result);
            self.copy_string_characters(
                var_left.value(),
                result.value(),
                self.int_ptr_constant(0),
                self.int_ptr_constant(0),
                word_left_length,
                StringEncoding::ONE_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            self.copy_string_characters(
                var_right.value(),
                result.value(),
                self.int_ptr_constant(0),
                word_left_length,
                word_right_length,
                StringEncoding::ONE_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            self.goto(done);
            self.bind(two_byte);
            {
                // Two-byte sequential string case
                let two_byte_result = TNode::<String>::from_t_node_seq_two_byte_string(
                    self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqTwoByteString(new_length),
                );
                bail_if_not_sequential();
                result.assign(two_byte_result);
                rt::object!(
                    left_two_byte = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    right_two_byte = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if(
                    TNode::from_t_node(
                        self.is_not_set_word32(TNode::from_t_node_int32_t(left_instance_type), STRING_ENCODING_MASK),
                    ),
                    left_two_byte,
                    GotoHint::None,
                );
                // Left is one-byte (right must be two-byte).
                self.copy_string_characters(
                    var_left.value(),
                    result.value(),
                    self.int_ptr_constant(0),
                    self.int_ptr_constant(0),
                    word_left_length,
                    StringEncoding::ONE_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                self.goto(right_two_byte);
                self.bind(left_two_byte);
                // Left is two-byte, right is unknown.
                self.copy_string_characters(
                    var_left.value(),
                    result.value(),
                    self.int_ptr_constant(0),
                    self.int_ptr_constant(0),
                    word_left_length,
                    StringEncoding::TWO_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                self.goto_if(
                    TNode::from_t_node(
                        self.is_not_set_word32(TNode::from_t_node_int32_t(right_instance_type), STRING_ENCODING_MASK),
                    ),
                    right_two_byte,
                    GotoHint::None,
                );
                // Left was two-byte, right is one-byte.
                self.copy_string_characters(
                    var_right.value(),
                    result.value(),
                    self.int_ptr_constant(0),
                    word_left_length,
                    word_right_length,
                    StringEncoding::ONE_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                self.goto(done);
                self.bind(right_two_byte);
                self.copy_string_characters(
                    var_right.value(),
                    result.value(),
                    self.int_ptr_constant(0),
                    word_left_length,
                    word_right_length,
                    StringEncoding::TWO_BYTE_ENCODING,
                    StringEncoding::TWO_BYTE_ENCODING,
                );
                self.goto(done);
            }
            self.bind(slow);
            // Try to unwrap indirect strings, restart the above attempt on success.
            self.maybe_deref_indirect_strings(var_left, left_instance_type, var_right, right_instance_type, non_cons);
            self.goto(runtime);
        }
        self.bind(runtime);
        result.assign(cast!(
            self,
            self.call_runtime_with_2_args_2::<Object, String, String>(
                FunctionId::StringAdd,
                TNode::<Object>::from_t_node_smi_union_object(context),
                left,
                right
            ),
            Object,
            String
        ));
        self.goto(done);
        self.bind(done);
        result.value()
    }

    /// Check if |string| is an indirect (thin or flat cons) string type that can
    /// be dereferenced by deref_indirect_string.
    pub unsafe fn branch_if_can_deref_indirect_string(
        &self,
        string: TNode<String>,
        instance_type: TNode<Int32T>,
        can_deref: Ptr<CodeAssemblerLabel>,
        cannot_deref: Ptr<CodeAssemblerLabel>,
    ) {
        let representation = self.word32_and(instance_type, self.int32_constant(STRING_REPRESENTATION_MASK as i32));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(representation),
                TNode::from_t_node_int32_t(self.int32_constant(kThinStringTag as i32)),
            )),
            can_deref,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_not_equal(
                TNode::from_t_node_int32_t(representation),
                TNode::from_t_node_int32_t(self.int32_constant(kConsStringTag as i32)),
            )),
            cannot_deref,
            GotoHint::None,
        );
        // Cons string.
        let rhs = self.load_object_field_as::<String, MachineTypeOf_2<String>>(
            TNode::from_t_node_string(string),
            offset_of!(ConsString, second) as i32,
        );
        self.goto_if(
            TNode::from_t_node(self.is_empty_string(
                TNode::from_t_node_string(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_189_VALUE.p() }),
            )),
            can_deref,
            GotoHint::None,
        );
        self.goto(cannot_deref);
    }

    /// Allocate an appropriate one- or two-byte ConsString with the first and
    /// second parts specified by |left| and |right|.
    /// Unpack an indirect (thin or flat cons) string type.
    pub unsafe fn deref_indirect_string(
        &self,
        var_string: Ptr<TypedCodeAssemblerVariable<String>>,
        instance_type: TNode<Int32T>,
    ) {
        const { assert!(offset_of!(ThinString, actual) as i32 == offset_of!(ConsString, first) as i32) };
        var_string.assign(self.load_object_field_as::<String, MachineTypeOf_2<String>>(
            TNode::from_t_node_string(var_string.value()),
            offset_of!(ThinString, actual) as i32,
        ));
    }

    /// Check if |var_string| has an indirect (thin or flat cons) string type, and
    /// unpack it if so.
    pub unsafe fn maybe_deref_indirect_string(
        &self,
        var_string: Ptr<TypedCodeAssemblerVariable<String>>,
        instance_type: TNode<Int32T>,
        did_deref: Ptr<CodeAssemblerLabel>,
        cannot_deref: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            deref = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_can_deref_indirect_string(var_string.value(), instance_type, deref, cannot_deref);
        self.bind(deref);
        self.deref_indirect_string(var_string, instance_type);
        self.goto(did_deref);
    }

    /// Check if |var_left| or |var_right| has an indirect (thin or flat cons)
    /// string type, and unpack it/them if so. Fall through if nothing was done.
    pub unsafe fn maybe_deref_indirect_strings(
        &self,
        var_left: Ptr<TypedCodeAssemblerVariable<String>>,
        left_instance_type: TNode<Int32T>,
        var_right: Ptr<TypedCodeAssemblerVariable<String>>,
        right_instance_type: TNode<Int32T>,
        did_something: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            did_nothing_left =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            did_something_left =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            didnt_do_anything =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.maybe_deref_indirect_string(var_left, left_instance_type, did_something_left, did_nothing_left);
        self.bind(did_something_left);
        self.maybe_deref_indirect_string(var_right, right_instance_type, did_something, did_something);
        self.bind(did_nothing_left);
        self.maybe_deref_indirect_string(var_right, right_instance_type, did_something, didnt_do_anything);
        self.bind(didnt_do_anything);
        // Fall through if neither string was an indirect string.
    }

    pub unsafe fn deref_indirect_string_t_node(
        &self,
        string: TNode<String>,
        instance_type: TNode<Int32T>,
        cannot_deref: Ptr<CodeAssemblerLabel>,
    ) -> TNode<String> {
        rt::object!(
            deref = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_can_deref_indirect_string(string, instance_type, deref, cannot_deref);
        self.bind(deref);
        const { assert!(offset_of!(ThinString, actual) as i32 == offset_of!(ConsString, first) as i32) };
        self.load_object_field_as::<String, MachineTypeOf_2<String>>(
            TNode::from_t_node_string(string),
            offset_of!(ThinString, actual) as i32,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringAddNoMapCheckAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringAdd_NoMapCheck".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            850,
        );
        assembler.emit_builtin_prolog(builtin::StringAdd_NoMapCheck);
        assembler.generate_string_add_no_map_check_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddNoMapCheckAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringAddNoMapCheckAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringAddNoMapCheckAssembler {
    pub unsafe fn generate_string_add_no_map_check_impl(&self) {
        let left = self.parameter(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_16::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1220_VALUE.p() }),
        );
        let right = self.parameter(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_16::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_750_VALUE.p() }),
        );
        let context = self.unchecked_parameter(ArrayIncludesHoleyDoublesDescriptorParameterIndices_16::CONTEXT);
        self.return_(TNode::from_t_node_string(self.string_add(context, left, right)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringAddNoMapCheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringAddNoMapCheckAssembler) { StringAddNoMapCheckAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SubString(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubStringAssembler::construct(state));
        state.set_initial_debug_information(c"SubString".p(), c"../../src/builtins/builtins-string-gen.cc".p(), 859);
        assembler.emit_builtin_prolog(builtin::SubString);
        assembler.generate_sub_string_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SubStringAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SubStringAssembler {
    pub unsafe fn generate_sub_string_impl(&self) {
        let string = self.parameter::<String>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_34::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_832_VALUE.p() }),
        );
        let from = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_34::From,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1561_VALUE.p() }),
        );
        let to = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_34::To,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1888_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_string(self.sub_string_int_ptr_t(
            string,
            self.smi_untag(from),
            self.smi_untag(to),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_34,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SubStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubStringAssembler) { SubStringAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    pub unsafe fn generate_string_relational_comparison(
        &self,
        left: TNode<String>,
        right: TNode<String>,
        op: StringBuiltinsAssemblerStringComparison,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_left = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(left, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_right = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(right, self.base_code_assembler.p())
        );
        rt::object!(
            if_less = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_equal = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_greater =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            restart = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_left.cast(), var_right.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(restart);
        self.bind(restart);
        let lhs = var_left.value();
        let rhs = var_right.value();
        // Fast check to see if {lhs} and {rhs} refer to the same String object.
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_string(lhs),
                TNode::from_t_node_string(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1157_VALUE.p() }),
            )),
            if_equal,
            GotoHint::None,
        );
        // Load instance types of {lhs} and {rhs}.
        let lhs_instance_type = self.load_instance_type(TNode::from_t_node_string(lhs));
        let rhs_instance_type = self.load_instance_type(TNode::from_t_node_string(rhs));
        // Combine the instance types into a single 16-bit value, so we can check
        // both of them at once.
        let both_instance_types = self.word32_or(
            TNode::from_t_node_uint16_t(lhs_instance_type),
            self.word32_shl(TNode::from_t_node_uint16_t(rhs_instance_type), self.int32_constant(8)),
        );
        // Check that both {lhs} and {rhs} are flat one-byte strings.
        let both_string_representation_and_encoding_mask =
            (STRING_REPRESENTATION_AND_ENCODING_MASK | (STRING_REPRESENTATION_AND_ENCODING_MASK << 8)) as i32;
        let both_seq_one_byte_string_tag = (SEQ_ONE_BYTE_STRING_TAG | (SEQ_ONE_BYTE_STRING_TAG << 8)) as i32;
        let both_seq_two_byte_string_tag = (SEQ_TWO_BYTE_STRING_TAG | (SEQ_TWO_BYTE_STRING_TAG << 8)) as i32;
        rt::object!(
            if_bothonebyteseqstrings =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bothtwobytesseqstrings =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notbothseqstrings =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let both_string_tags =
            self.word32_and(both_instance_types, self.int32_constant(both_string_representation_and_encoding_mask));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(both_string_tags),
                TNode::from_t_node_int32_t(self.int32_constant(both_seq_one_byte_string_tag)),
            )),
            if_bothonebyteseqstrings,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(both_string_tags),
                TNode::from_t_node_int32_t(self.int32_constant(both_seq_two_byte_string_tag)),
            )),
            if_bothtwobytesseqstrings,
            if_notbothseqstrings,
            BranchHint::None,
        );
        self.bind(if_bothonebyteseqstrings);
        self.generate_seq_string_relational_comparison_seq_one_byte_string(lhs, rhs, if_less, if_equal, if_greater);
        self.bind(if_bothtwobytesseqstrings);
        self.generate_seq_string_relational_comparison_seq_two_byte_string(lhs, rhs, if_less, if_equal, if_greater);
        self.bind(if_notbothseqstrings);
        // Try to unwrap indirect strings, restart the above attempt on success.
        self.maybe_deref_indirect_strings(
            var_left,
            TNode::from_t_node_uint16_t(lhs_instance_type),
            var_right,
            TNode::from_t_node_uint16_t(rhs_instance_type),
            restart,
        );
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan => {
                self.tail_call_runtime_with_2_args_2::<String, String>(
                    FunctionId::StringLessThan,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::LessThanOrEqual => {
                self.tail_call_runtime_with_2_args_2::<String, String>(
                    FunctionId::StringLessThanOrEqual,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::GreaterThan => {
                self.tail_call_runtime_with_2_args_2::<String, String>(
                    FunctionId::StringGreaterThan,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                self.tail_call_runtime_with_2_args_2::<String, String>(
                    FunctionId::StringGreaterThanOrEqual,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    lhs,
                    rhs,
                );
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                self.tail_call_runtime_with_2_args_2::<String, String>(
                    FunctionId::StringCompare,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    lhs,
                    rhs,
                );
            }
        }
        self.bind(if_less);
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan
            | StringBuiltinsAssemblerStringComparison::LessThanOrEqual => {
                self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
            }
            StringBuiltinsAssemblerStringComparison::GreaterThan
            | StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                self.return_(TNode::from_t_node_smi(self.smi_constant_i32(-1)));
            }
        }
        self.bind(if_equal);
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan
            | StringBuiltinsAssemblerStringComparison::GreaterThan => {
                self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
            }
            StringBuiltinsAssemblerStringComparison::LessThanOrEqual
            | StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                self.return_(TNode::from_t_node_smi(self.smi_constant_i32(0)));
            }
        }
        self.bind(if_greater);
        match op {
            StringBuiltinsAssemblerStringComparison::LessThan
            | StringBuiltinsAssemblerStringComparison::LessThanOrEqual => {
                self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
            }
            StringBuiltinsAssemblerStringComparison::GreaterThan
            | StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual => {
                self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
            }
            StringBuiltinsAssemblerStringComparison::Compare => {
                self.return_(TNode::from_t_node_smi(self.smi_constant_i32(1)));
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringEqual(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringEqualAssembler::construct(state));
        state.set_initial_debug_information(c"StringEqual".p(), c"../../src/builtins/builtins-string-gen.cc".p(), 1100);
        assembler.emit_builtin_prolog(builtin::StringEqual);
        assembler.generate_string_equal_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringEqualAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringEqualAssembler {
    pub unsafe fn generate_string_equal_impl(&self) {
        let left = self.parameter(
            StringEqualDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_947_VALUE.p() }),
        );
        let right = self.parameter(
            StringEqualDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1500_VALUE.p() }),
        );
        let length = self.unchecked_parameter(StringEqualDescriptorParameterIndices::Length);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        self.generate_string_equal(left, right, length);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringEqualAssembler) { StringEqualAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringLessThan(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringLessThanAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringLessThan".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1110,
        );
        assembler.emit_builtin_prolog(builtin::StringLessThan);
        assembler.generate_string_less_than_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLessThanAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringLessThanAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringLessThanAssembler {
    pub unsafe fn generate_string_less_than_impl(&self) {
        let left = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1409_VALUE.p() }),
        );
        let right = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_314_VALUE.p() }),
        );
        self.generate_string_relational_comparison(left, right, StringBuiltinsAssemblerStringComparison::LessThan);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringLessThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringLessThanAssembler) { StringLessThanAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringLessThanOrEqual(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringLessThanOrEqualAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringLessThanOrEqual".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1116,
        );
        assembler.emit_builtin_prolog(builtin::StringLessThanOrEqual);
        assembler.generate_string_less_than_or_equal_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLessThanOrEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringLessThanOrEqualAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringLessThanOrEqualAssembler {
    pub unsafe fn generate_string_less_than_or_equal_impl(&self) {
        let left = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1694_VALUE.p() }),
        );
        let right = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1756_VALUE.p() }),
        );
        self.generate_string_relational_comparison(
            left,
            right,
            StringBuiltinsAssemblerStringComparison::LessThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringLessThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringLessThanOrEqualAssembler) { StringLessThanOrEqualAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringGreaterThan(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringGreaterThanAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringGreaterThan".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1123,
        );
        assembler.emit_builtin_prolog(builtin::StringGreaterThan);
        assembler.generate_string_greater_than_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGreaterThanAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringGreaterThanAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringGreaterThanAssembler {
    pub unsafe fn generate_string_greater_than_impl(&self) {
        let left = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1509_VALUE.p() }),
        );
        let right = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_26_VALUE.p() }),
        );
        self.generate_string_relational_comparison(left, right, StringBuiltinsAssemblerStringComparison::GreaterThan);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringGreaterThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringGreaterThanAssembler) { StringGreaterThanAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringCompare(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringCompareAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringCompare".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1130,
        );
        assembler.emit_builtin_prolog(builtin::StringCompare);
        assembler.generate_string_compare_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCompareAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringCompareAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringCompareAssembler {
    pub unsafe fn generate_string_compare_impl(&self) {
        let left = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1529_VALUE.p() }),
        );
        let right = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_552_VALUE.p() }),
        );
        self.generate_string_relational_comparison(left, right, StringBuiltinsAssemblerStringComparison::Compare);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringCompareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringCompareAssembler) { StringCompareAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringGreaterThanOrEqual(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringGreaterThanOrEqualAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringGreaterThanOrEqual".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1136,
        );
        assembler.emit_builtin_prolog(builtin::StringGreaterThanOrEqual);
        assembler.generate_string_greater_than_or_equal_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGreaterThanOrEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringGreaterThanOrEqualAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringGreaterThanOrEqualAssembler {
    pub unsafe fn generate_string_greater_than_or_equal_impl(&self) {
        let left = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() }),
        );
        let right = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_957_VALUE.p() }),
        );
        self.generate_string_relational_comparison(
            left,
            right,
            StringBuiltinsAssemblerStringComparison::GreaterThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringGreaterThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringGreaterThanOrEqualAssembler) {
        StringGreaterThanOrEqualAssembler::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// Duplicate of string builtins for wasm. The only difference is that these
    /// builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
    /// instrumented to check if they are running on a secondary stack and switch
    /// back to the central stack before calling a runtime function or a JS builtin
    /// if needed.
    #[cfg(feature = "builtins")]
    pub unsafe fn WasmJSStringEqual(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        rt::object!(assembler = WasmJSStringEqualAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmJSStringEqual".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1149,
        );
        assembler.emit_builtin_prolog(builtin::WasmJSStringEqual);
        assembler.generate_wasm_js_string_equal_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSStringEqualAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WasmJSStringEqualAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WasmJSStringEqualAssembler {
    pub unsafe fn generate_wasm_js_string_equal_impl(&self) {
        let left = self.parameter(
            StringEqualDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_164_VALUE.p() }),
        );
        let right = self.parameter(
            StringEqualDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1483_VALUE.p() }),
        );
        let length = self.unchecked_parameter(StringEqualDescriptorParameterIndices::Length);
        // Callers must handle the case where {lhs} and {rhs} refer to the same
        // String object.
        self.generate_string_equal(left, right, length);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        StringBuiltinsAssembler::construct(self, state);
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WasmJSStringEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmJSStringEqualAssembler) { WasmJSStringEqualAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WasmStringAdd_NoMapCheck(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmStringAddNoMapCheckAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmStringAdd_NoMapCheck".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1165,
        );
        assembler.emit_builtin_prolog(builtin::WasmStringAdd_NoMapCheck);
        assembler.generate_wasm_string_add_no_map_check_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAddNoMapCheckAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WasmStringAddNoMapCheckAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WasmStringAddNoMapCheckAssembler {
    pub unsafe fn generate_wasm_string_add_no_map_check_impl(&self) {
        let left = self.parameter(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_35::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1740_VALUE.p() }),
        );
        let right = self.parameter(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_35::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_283_VALUE.p() }),
        );
        let context = self.unchecked_parameter(ArrayIncludesHoleyDoublesDescriptorParameterIndices_35::CONTEXT);
        self.return_(TNode::from_t_node_string(self.string_add(context, left, right)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WasmStringAddNoMapCheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringAddNoMapCheckAssembler) { WasmStringAddNoMapCheckAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WasmStringCompare(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmStringCompareAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmStringCompare".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1174,
        );
        assembler.emit_builtin_prolog(builtin::WasmStringCompare);
        assembler.generate_wasm_string_compare_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCompareAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WasmStringCompareAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WasmStringCompareAssembler {
    pub unsafe fn generate_wasm_string_compare_impl(&self) {
        let left = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_900_VALUE.p() }),
        );
        let right = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2059_VALUE.p() }),
        );
        self.generate_string_relational_comparison(left, right, StringBuiltinsAssemblerStringComparison::Compare);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WasmStringCompareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringCompareAssembler) { WasmStringCompareAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    #[cfg(feature = "builtins")]
    pub unsafe fn StringFromCodePointAt(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        rt::object!(assembler = StringFromCodePointAtAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringFromCodePointAt".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1191,
        );
        assembler.emit_builtin_prolog(builtin::StringFromCodePointAt);
        assembler.generate_string_from_code_point_at_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAtAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringFromCodePointAtAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringFromCodePointAtAssembler {
    pub unsafe fn generate_string_from_code_point_at_impl(&self) {
        let receiver = self.parameter(
            StringAtAsStringDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1050_VALUE.p() }),
        );
        let position = self.unchecked_parameter(StringAtAsStringDescriptorParameterIndices::Position);
        // TODO(sigurds) Figure out if passing length as argument pays off.
        let length = self.load_string_length_as_word(receiver);
        // Load the character code at the {position} from the {receiver}.
        let code = self.load_surrogate_pair_at(receiver, length, position, UnicodeEncoding::UTF16);
        // Create a String from the UTF16 encoded code point
        let result = self.string_from_single_utf16_encoded_code_point(code);
        self.return_(TNode::from_t_node_string(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        StringBuiltinsAssembler::construct(self, state);
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringFromCodePointAtAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringFromCodePointAtAssembler) { StringFromCodePointAtAssembler::destroy(&*this) }
}

impl Generate {
    // -----------------------------------------------------------------------------
    // ES6 section 21.1 String Objects

    /// https://tc39.es/ecma262/#sec-string.fromcharcode
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    #[cfg(feature = "builtins")]
    pub unsafe fn StringFromCharCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        rt::object!(assembler = StringFromCharCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringFromCharCode".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1211,
        );
        assembler.emit_builtin_prolog(builtin::StringFromCharCode);
        assembler.generate_string_from_char_code_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringFromCharCodeAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringFromCharCodeAssembler {
    pub unsafe fn generate_string_from_char_code_impl(&self) {
        // TODO(ishell): use constants from Descriptor once the JSFunction linkage
        // arguments are reordered.
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117::JSActualArgumentsCount);
        let mut context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_443_VALUE.p() }),
        );
        rt::local!(arguments = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let unsigned_argc = self.unsigned(TNode::from_t_node_int32_t(
            self.truncate_int_ptr_to_int32(arguments.get_length_without_receiver()),
        ));
        // Check if we have exactly one argument (plus the implicit receiver), i.e.
        // if the parent frame is not an inlined arguments frame.
        rt::object!(
            if_oneargument =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notoneargument =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(arguments.get_length_without_receiver()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)),
            )),
            if_oneargument,
            if_notoneargument,
            BranchHint::None,
        );
        self.bind(if_oneargument);
        // Single argument case, perform fast single character string cache lookup
        // for one-byte code units, or fall back to creating a single character
        // string on the fly otherwise.
        let code = TNode::<Object>::from_t_node_js_any(arguments.at_index_i32(0));
        let code32 = self.truncate_tagged_to_word32(context, code);
        const { assert!(String::MAX_UTF16_CODE_UNIT == MAX_UINT16) };
        let mut code16 = self.truncate_word32_to_uint16(code32);
        let result = self.string_from_single_char_code_uint16_t(code16);
        arguments.pop_and_return(TNode::from_t_node_string(result));
        let mut code16 = TNode::<Word32T>::new();
        self.bind(if_notoneargument);
        rt::object!(
            two_byte = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Assume that the resulting string contains only one-byte characters.
        let mut one_byte_result = TNode::<String>::from_t_node_seq_one_byte_string_union(
            self.base_torque_generated_exported_macros_assembler.AllocateSeqOneByteString(unsigned_argc),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_max_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        // Iterate over the incoming arguments, converting them to 8-bit character
        // codes. Stop if any of the conversions generates a code that doesn't fit
        // in 8 bits.
        let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_max_index.cast()]), self.zone());
        {
            rt::object!(
                function<*const __policy_storage, *mut TNode<JSAny>>,
                t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
                >(StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
                    this_: self.p(),
                    context: context.p(),
                    code16: code16.p(),
                    two_byte,
                    var_max_index,
                    one_byte_result: one_byte_result.p()
                })
            );
            arguments.for_each_code_assembler_variable_list(vars.p(), t, TNode::new(), TNode::new());
        }
        arguments.pop_and_return(TNode::from_t_node_string(one_byte_result));
        self.bind(two_byte);
        // At least one of the characters in the string requires a 16-bit
        // representation.  Allocate a SeqTwoByteString to hold the resulting
        // string.
        let mut two_byte_result = TNode::<String>::from_t_node_seq_two_byte_string_union(
            self.base_torque_generated_exported_macros_assembler.AllocateSeqTwoByteString(unsigned_argc),
        );
        // Copy the characters that have already been put in the 8-bit string into
        // their corresponding positions in the new 16-bit string.
        let zero = self.int_ptr_constant(0);
        self.copy_string_characters::<String>(
            one_byte_result,
            two_byte_result,
            zero,
            zero,
            var_max_index.value(),
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::TWO_BYTE_ENCODING,
        );
        // Write the character that caused the 8-bit to 16-bit fault.
        let max_index_offset = self.element_offset_from_index::<IntPtrT>(
            var_max_index.value(),
            ElementsKind::UINT16_ELEMENTS,
            SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        );
        self.store_no_write_barrier_with_value(
            MachineRepresentation::Word16,
            two_byte_result.to_node_ptr(),
            max_index_offset.to_node_ptr(),
            code16.to_node_ptr(),
        );
        var_max_index.assign(self.int_ptr_add(var_max_index.value(), self.int_ptr_constant(1)));
        // Resume copying the passed-in arguments from the same place where the
        // 8-bit copy stopped, but this time copying over all of the characters
        // using a 16-bit representation.
        {
            rt::object!(
                function<*const __policy_storage, *mut TNode<JSAny>>,
                t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
                >(StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
                    this_: self.p(),
                    context: context.p(),
                    var_max_index,
                    two_byte_result: two_byte_result.p()
                })
            );
            arguments.for_each_code_assembler_variable_list(vars.p(), t, var_max_index.value(), TNode::new());
        }
        arguments.pop_and_return(TNode::from_t_node_string(two_byte_result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
    pub this_: Ptr<StringFromCharCodeAssembler>,
    pub context: Ptr<TNode<Context>>,
    pub code16: Ptr<TNode<Word32T>>,
    pub two_byte: Ptr<CodeAssemblerLabel>,
    pub var_max_index: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
    pub one_byte_result: Ptr<TNode<String>>,
}

#[cfg(feature = "builtins")]
impl StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure {
    #[inline]
    pub unsafe fn call(&self, arg: TNode<Object>) {
        let code32 = self.this_.truncate_tagged_to_word32(*self.context, arg);
        const { assert!(String::MAX_UTF16_CODE_UNIT == MAX_UINT16) };
        *self.code16.m() = TNode::from_t_node_uint16_t(self.this_.truncate_word32_to_uint16(code32));
        self.this_.goto_if(
            TNode::from_t_node(self.this_.int32_greater_than(
                *self.code16,
                TNode::from_t_node_int32_t(self.this_.int32_constant(String::MAX_ONE_BYTE_CHAR_CODE)),
            )),
            self.two_byte,
            GotoHint::None,
        );
        // The {code16} fits into the SeqOneByteString {one_byte_result}.
        let offset = self.this_.element_offset_from_index::<IntPtrT>(
            self.var_max_index.value(),
            ElementsKind::UINT8_ELEMENTS,
            SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        );
        self.this_.store_no_write_barrier_with_value(
            MachineRepresentation::Word8,
            self.one_byte_result.to_node_ptr(),
            offset.to_node_ptr(),
            self.code16.to_node_ptr(),
        );
        self.var_max_index.assign(self.this_.int_ptr_add(self.var_max_index.value(), self.this_.int_ptr_constant(1)));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
    pub this_: Ptr<StringFromCharCodeAssembler>,
    pub context: Ptr<TNode<Context>>,
    pub var_max_index: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
    pub two_byte_result: Ptr<TNode<String>>,
}

#[cfg(feature = "builtins")]
impl StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 {
    #[inline]
    pub unsafe fn call(&self, arg: TNode<Object>) {
        let code32 = self.this_.truncate_tagged_to_word32(*self.context, arg);
        const { assert!(String::MAX_UTF16_CODE_UNIT == MAX_UINT16) };
        let code16 = self.this_.truncate_word32_to_uint16(code32);
        let offset = self.this_.element_offset_from_index::<IntPtrT>(
            self.var_max_index.value(),
            ElementsKind::UINT16_ELEMENTS,
            SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        );
        self.this_.store_no_write_barrier_with_value(
            MachineRepresentation::Word16,
            self.two_byte_result.to_node_ptr(),
            offset.to_node_ptr(),
            code16.to_node_ptr(),
        );
        self.var_max_index.assign(self.this_.int_ptr_add(self.var_max_index.value(), self.this_.int_ptr_constant(1)));
    }
}

#[cfg(feature = "builtins")]
impl StringFromCharCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        StringBuiltinsAssembler::construct(self, state);
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringFromCharCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringFromCharCodeAssembler) { StringFromCharCodeAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    pub unsafe fn maybe_call_function_at_symbol(
        &self,
        context: TNode<Context>,
        object: TNode<JSAny>,
        maybe_string: TNode<Object>,
        symbol: Handle_2<Symbol>,
        additional_property_to_check: DescriptorIndexNameValue,
        regexp_call: Ptr<function_6>,
        generic_call: Ptr<function<*const __policy_storage, *mut TNode<Object>>>,
    ) {
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(object))), out, GotoHint::None);
        let map = self.load_map(cast!(self, object, JSAny, HeapObject));
        // Most of the time, {object} is a string or a regexp.
        self.goto_if(TNode::from_t_node(self.is_string_map(map)), out, GotoHint::None);
        // Take the fast path for RegExps.
        // There's two conditions: {object} needs to be a fast regexp, and
        // {maybe_string} must be a string (we can't call ToString on the fast path
        // since it may mutate {object}).
        {
            rt::object!(
                stub_call =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                slow_lookup =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let heap_object = cast!(self, object, JSAny, HeapObject);
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_string))),
                slow_lookup,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_string(cast!(self, maybe_string, Object, HeapObject))),
                slow_lookup,
                GotoHint::None,
            );
            // Note we don't run a full (= permissive) check here, because passing the
            // check implies calling the fast variants of target builtins, which assume
            // we've already made their appropriate fast path checks. This is not the
            // case though; e.g.: some of the target builtins access flag getters.
            // TODO(jgruber): Handle slow flag accesses on the fast path and make this
            // permissive.
            rt::object!(regexp_asm = RegExpBuiltinsAssembler::construct(self.state()));
            regexp_asm.branch_if_fast_regexp(
                context,
                heap_object,
                map,
                Flags::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
                optional_3::from_value_2(additional_property_to_check),
                stub_call,
                slow_lookup,
            );
            self.bind(stub_call);
            // TODO(jgruber): Add a no-JS scope once it exists.
            regexp_call.call();
            self.bind(slow_lookup);
            self.goto_if_not(TNode::from_t_node(self.is_js_receiver_map(map)), out, GotoHint::None);
        }
        // Fall back to a slow lookup of {heap_object[symbol]}.
        //
        // The spec uses get_method({heap_object}, {symbol}), which has a few quirks:
        // * null values are turned into undefined, and
        // * an exception is thrown if the value is not undefined, null, or callable.
        // We handle the former by jumping to {out} for null values as well, while
        // the latter is already handled by the Call({maybe_func}) operation.
        let maybe_func =
            TNode::<Object>::from_t_node_js_any(self.get_property(context, object, Handle_2::from_handle(symbol)));
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                maybe_func,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_950_VALUE.p() }),
            )),
            out,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_null(
                maybe_func,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_726_VALUE.p() }),
            )),
            out,
            GotoHint::None,
        );
        // Attempt to call the function.
        generic_call.call_2(maybe_func);
        self.bind(out);
    }

    pub unsafe fn index_of_dollar_char(&self, context: TNode<Context>, string: TNode<String>) -> TNode<Smi> {
        let dollar_string = TNode::<String>::from_t_node_internalized_string(
            self.heap_constant_no_hole::<InternalizedString, Handle_2<InternalizedString>>(
                self.isolate().factory().dollar_string(),
            ),
        );
        let dollar_ix = cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, String, Smi>(
                builtin::StringIndexOf,
                TNode::from_t_node_context(context),
                string,
                dollar_string,
                self.smi_constant_i32(0)
            ),
            Object,
            Smi
        );
        dollar_ix
    }

    /// https://tc39.es/ecma262/#sec-getsubstitution
    pub unsafe fn get_substitution(
        &self,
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
            >(replace_string, self.base_code_assembler.p())
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // In this primitive implementation we simply look for the next '$' char in
        // {replace_string}. If it doesn't exist, we can simply return
        // {replace_string} itself. If it does, then we delegate to
        // String::get_substitution, passing in the index of the first '$' to avoid
        // repeated scanning work.
        // TODO(jgruber): Possibly extend this in the future to handle more complex
        // cases without runtime calls.

        let dollar_index = self.index_of_dollar_char(context, replace_string);
        self.branch_integral_t(TNode::from_t_node(self.smi_is_negative(dollar_index)), out, runtime, BranchHint::None);
        self.bind(runtime);
        let matched = self.call_builtin_with_3_args::<Object, String, IntPtrT, IntPtrT>(
            builtin::StringSubstring,
            TNode::from_t_node_context(context),
            subject_string,
            self.smi_untag(match_start_index),
            self.smi_untag(match_end_index),
        );
        let replacement_string = cast!(
            self,
            self.call_runtime_string(
                FunctionId::GetSubstitution,
                TNode::from_t_node_context(context),
                matched,
                subject_string,
                match_start_index,
                replace_string,
                dollar_index
            ),
            Object,
            String
        );
        var_result.assign(replacement_string);
        self.goto(out);
        self.bind(out);
        var_result.value()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.replace
    #[cfg(feature = "builtins")]
    pub unsafe fn StringPrototypeReplace(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        rt::object!(assembler = StringPrototypeReplaceAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringPrototypeReplace".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1429,
        );
        assembler.emit_builtin_prolog(builtin::StringPrototypeReplace);
        assembler.generate_string_prototype_replace_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeReplaceAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringPrototypeReplaceAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringPrototypeReplaceAssembler {
    pub unsafe fn generate_string_prototype_replace_impl(&self) {
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1934_VALUE.p() }),
        );
        let search = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Search,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1400_VALUE.p() }),
        );
        let replace = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Replace,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1480_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_755_VALUE.p() }),
        );
        let smi_zero = self.smi_constant_i32(0);
        self.base_torque_generated_exported_macros_assembler.RequireObjectCoercible(
            context,
            receiver,
            c"String.prototype.replace".p(),
        );
        // Redirect to replacer method if {search} is an Object and
        // {search[@@replace]} is not undefined.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let if_regexp_call = move || {
                self.return_(self.call_builtin_with_3_args::<Object, JSAny, JSAny, JSAny>(
                    builtin::RegExpReplace,
                    TNode::from_t_node_context(context),
                    search,
                    receiver,
                    replace,
                ));
            };
            let if_generic_call =
                GenerateStringPrototypeReplaceImplClosure { this_: self.p(), context, search, receiver, replace };
            {
                rt::temp!(t, function_6);
                rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Object>>);
                self.maybe_call_function_at_symbol(
                    context,
                    search,
                    TNode::from_t_node_js_any(receiver),
                    self.isolate().factory().replace_symbol(),
                    DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::SYMBOL_REPLACE_FUNCTION_DESCRIPTOR_INDEX,
                        name_root_index: RootIndex::KreplaceSymbol,
                        expected_value_context_index: ContextField::REGEXP_REPLACE_FUNCTION_INDEX as i32,
                    },
                    {
                        *t.p().m() = rt::function!(if_regexp_call());
                        t.live()
                    },
                    {
                        t_2.p().construct(if_generic_call);
                        t_2.live()
                    },
                );
            }
            self.goto(next);
            self.bind(next);
        }
        // Convert {receiver} and {search} to strings.

        let subject_string = self.to_string_inline(context, TNode::from_t_node_js_any(receiver));
        let search_string = self.to_string_inline(context, TNode::from_t_node_js_any(search));
        let subject_length = self.load_string_length_as_word(subject_string);
        let search_length = self.load_string_length_as_word(search_string);
        // Fast-path single-char {search}, long cons {receiver}, and simple string
        // {replace}.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.word_equal(
                    TNode::from_t_node_int_ptr_t(search_length),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)),
                )),
                next,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.int_ptr_greater_than(
                    TNode::from_t_node_int_ptr_t(subject_length),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0xFF)),
                )),
                next,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(replace))),
                next,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_string(cast!(self, replace, JSAny, HeapObject))),
                next,
                GotoHint::None,
            );
            let replace_string = cast!(self, replace, JSAny, String);
            let subject_instance_type = self.load_instance_type(TNode::from_t_node_string(subject_string));
            self.goto_if_not(
                TNode::from_t_node(
                    self.is_cons_string_instance_type(TNode::from_t_node_uint16_t(subject_instance_type)),
                ),
                next,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_positive_smi(TNode::from_t_node_smi(
                    self.index_of_dollar_char(context, replace_string),
                ))),
                next,
                GotoHint::None,
            );
            // Searching by traversing a cons string tree and replace with cons of
            // slices works only when the replaced string is a single character, being
            // replaced by a simple string and only pays off for long strings.
            // TODO(jgruber): Reevaluate if this is still beneficial.
            // TODO(jgruber): TailCallRuntime when it correctly handles adapter frames.
            self.return_(self.call_runtime_with_3_args_2::<String, String, String>(
                FunctionId::StringReplaceOneCharWithString,
                TNode::from_t_node_context(context),
                subject_string,
                search_string,
                replace_string,
            ));
            self.bind(next);
        }
        // TODO(jgruber): Extend StringIndexOf to handle two-byte strings and
        // longer substrings - we can handle up to 8 chars (one-byte) / 4 chars
        // (2-byte).

        let match_start_index = cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, String, Smi>(
                builtin::StringIndexOf,
                TNode::from_t_node_context(context),
                subject_string,
                search_string,
                smi_zero
            ),
            Object,
            Smi
        );
        // Early exit if no match found.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                return_subject =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(TNode::from_t_node(self.smi_is_negative(match_start_index)), next, GotoHint::None);
            // The spec requires to perform ToString(replace) if the {replace} is not
            // callable even if we are going to exit here.
            // Since ToString() being applied to Smi does not have side effects for
            // numbers we can skip it.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(replace))),
                return_subject,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_callable_map(self.load_map(cast!(self, replace, JSAny, HeapObject)))),
                return_subject,
                GotoHint::None,
            );
            // TODO(jgruber): Could introduce ToStringSideeffectsStub which only
            // performs observable parts of ToString.
            self.to_string_inline(context, TNode::from_t_node_js_any(replace));
            self.goto(return_subject);
            self.bind(return_subject);
            self.return_(TNode::from_t_node_string(subject_string));
            self.bind(next);
        }
        let match_end_index = self.smi_add(match_start_index, self.smi_from_int_ptr(search_length));
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(
                TNode::<String>::from_t_node_internalized_string_read_only(self.empty_string_constant()),
                self.base_code_assembler.p()
            )
        );
        // Compute the prefix.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(TNode::from_t_node(self.smi_equal(match_start_index, smi_zero)), next, GotoHint::None);
            let prefix = cast!(
                self,
                self.call_builtin_with_3_args::<Object, String, IntPtrT, IntPtrT>(
                    builtin::StringSubstring,
                    TNode::from_t_node_context(context),
                    subject_string,
                    self.int_ptr_constant(0),
                    self.smi_untag(match_start_index)
                ),
                Object,
                String
            );
            var_result.assign(prefix);
            self.goto(next);
            self.bind(next);
        }
        // Compute the string to replace with.

        rt::object!(
            if_iscallablereplace =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notcallablereplace =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(replace))),
            if_notcallablereplace,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_callable_map(self.load_map(cast!(self, replace, JSAny, HeapObject)))),
            if_iscallablereplace,
            if_notcallablereplace,
            BranchHint::None,
        );
        self.bind(if_iscallablereplace);
        let replacement =
            TNode::<Object>::from_t_node_js_any(self.call_js_any_with_3_args::<JSAny, String, Smi, String>(
                context,
                replace,
                TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                search_string,
                match_start_index,
                subject_string,
            ));
        let replacement_string = self.to_string_inline(context, replacement);
        var_result.assign(cast!(
            self,
            self.call_builtin_with_2_args::<Object, String, String>(
                builtin::StringAdd_NoMapCheck,
                TNode::from_t_node_context(context),
                var_result.value(),
                replacement_string
            ),
            Object,
            String
        ));
        self.goto(out);
        self.bind(if_notcallablereplace);
        let replace_string = self.to_string_inline(context, TNode::from_t_node_js_any(replace));
        let replacement = TNode::<Object>::from_t_node_string(self.get_substitution(
            context,
            subject_string,
            match_start_index,
            match_end_index,
            replace_string,
        ));
        var_result.assign(cast!(
            self,
            self.call_builtin_with_2_args::<Object, String, Object>(
                builtin::StringAdd_NoMapCheck,
                TNode::from_t_node_context(context),
                var_result.value(),
                replacement
            ),
            Object,
            String
        ));
        self.goto(out);
        self.bind(out);
        let suffix = self.call_builtin_with_3_args::<Object, String, IntPtrT, IntPtrT>(
            builtin::StringSubstring,
            TNode::from_t_node_context(context),
            subject_string,
            self.smi_untag(match_end_index),
            subject_length,
        );
        let result = self.call_builtin_with_2_args::<Object, String, Object>(
            builtin::StringAdd_NoMapCheck,
            TNode::from_t_node_context(context),
            var_result.value(),
            suffix,
        );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStringPrototypeReplaceImplClosure {
    pub this_: Ptr<StringPrototypeReplaceAssembler>,
    pub context: TNode<Context>,
    pub search: TNode<JSAny>,
    pub receiver: TNode<JSAny>,
    pub replace: TNode<JSAny>,
}

#[cfg(feature = "builtins")]
impl GenerateStringPrototypeReplaceImplClosure {
    #[inline]
    pub unsafe fn call(&self, fn_: TNode<Object>) {
        self.this_.return_(TNode::from_t_node_js_any(self.this_.call_js_any_with_2_args::<Object, JSAny>(
            self.context,
            fn_,
            self.search,
            self.receiver,
            self.replace,
        )));
    }
}

#[cfg(feature = "builtins")]
impl StringPrototypeReplaceAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-string.prototype.replace
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        StringBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-string.prototype.replace
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringPrototypeReplaceAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeReplaceAssembler) { StringPrototypeReplaceAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.matchAll
    #[cfg(feature = "builtins")]
    pub unsafe fn StringPrototypeMatchAll(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        rt::object!(assembler = StringPrototypeMatchAllAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringPrototypeMatchAll".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1594,
        );
        assembler.emit_builtin_prolog(builtin::StringPrototypeMatchAll);
        assembler.generate_string_prototype_match_all_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeMatchAllAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringPrototypeMatchAllAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringPrototypeMatchAllAssembler {
    pub unsafe fn generate_string_prototype_match_all_impl(&self) {
        let method_name = c"String.prototype.matchAll".p();
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1397_VALUE.p() }),
        );
        let maybe_regexp = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::Regexp,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1005_VALUE.p() }),
        );
        let receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1453_VALUE.p() }),
        );
        let native_context = self.load_native_context(context);
        // 1. Let O be ? RequireObjectCoercible(this value).
        self.base_torque_generated_exported_macros_assembler.RequireObjectCoercible(context, receiver, method_name);
        rt::object!(regexp_asm = RegExpMatchAllAssembler::construct(self.state()));
        {
            rt::object!(
                fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                throw_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                throw_flags_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                maybe_call_matcher =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // 2. If regexp is an Object, then
            //   a. Let isRegExp be ? IsRegExp(regexp).
            //   b. If isRegExp is true, then
            //     i. Let flags be ? Get(regexp, "flags").
            //    ii. Perform ? RequireObjectCoercible(flags).
            //   iii. If ? ToString(flags) does not contain "g", throw a
            //        type_error exception.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(maybe_regexp))),
                next,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_js_receiver(cast!(self, maybe_regexp, JSAny, HeapObject))),
                next,
                GotoHint::None,
            );
            let heap_maybe_regexp = cast!(self, maybe_regexp, JSAny, JSAnyNotSmi);
            regexp_asm.branch_if_fast_regexp_for_match(
                context,
                TNode::from_t_node_js_any_not_smi(heap_maybe_regexp),
                fast,
                slow,
            );
            self.bind(fast);
            let is_global = regexp_asm
                .fast_flag_getter(cast!(self, heap_maybe_regexp, JSAnyNotSmi, JSRegExp), JSRegExpFlag::Global);
            self.branch_integral_t(
                TNode::from_t_node(is_global),
                maybe_call_matcher,
                throw_exception,
                BranchHint::None,
            );
            self.bind(slow);
            self.goto_if_not(
                TNode::from_t_node(regexp_asm.base_torque_generated_exported_macros_assembler.IsRegExp(
                    TNode::from_t_node_native_context(native_context),
                    TNode::from_t_node_js_any_not_smi(heap_maybe_regexp),
                )),
                maybe_call_matcher,
                GotoHint::None,
            );
            let flags = TNode::<Object>::from_t_node_js_any(self.get_property(
                context,
                TNode::from_t_node_js_any_not_smi(heap_maybe_regexp),
                Handle_2::from_handle(self.isolate().factory().flags_string()),
            ));
            // TODO(syg): Implement a RequireObjectCoercible with more flexible error
            // messages.
            self.goto_if(TNode::from_t_node(self.is_null_or_undefined(flags)), throw_flags_exception, GotoHint::None);
            let flags_string = self.to_string_inline(context, flags);
            let global_char_string = self.string_constant(c"g".p());
            let global_ix = cast!(
                self,
                self.call_builtin_with_3_args::<Object, String, String, Smi>(
                    builtin::StringIndexOf,
                    TNode::from_t_node_context(context),
                    flags_string,
                    global_char_string,
                    self.smi_constant_i32(0)
                ),
                Object,
                Smi
            );
            self.branch_integral_t(
                TNode::from_t_node(self.smi_equal(global_ix, self.smi_constant_i32(-1))),
                throw_exception,
                maybe_call_matcher,
                BranchHint::None,
            );
            self.bind(throw_exception);
            self.throw_type_error(context, MessageTemplate::RegExpGlobalInvokedOnNonGlobal, method_name, Ptr::null());
            self.bind(throw_flags_exception);
            self.throw_type_error(
                context,
                MessageTemplate::StringMatchAllNullOrUndefinedFlags,
                Ptr::null(),
                Ptr::null(),
            );
            //   a. Let matcher be ? GetMethod(regexp, %Symbol.matchAll%).
            //   b. If matcher is not undefined, then
            //     i. Return ? Call(matcher, regexp, « O »).
            self.bind(maybe_call_matcher);
            {
                let if_regexp_call = {
                    let receiver = receiver.p();
                    let context = context.p();
                    let native_context = native_context.p();
                    let maybe_regexp = maybe_regexp.p();
                    move || {
                        // maybe_call_function_at_symbol guarantees fast path is chosen only if
                        // maybe_regexp is a fast regexp and receiver is a string.
                        let s = cast!(self, *receiver, JSAny, String);
                        self.return_(TNode::from_t_node_js_any(
                            self.base_torque_generated_exported_macros_assembler.RegExpPrototypeMatchAllImpl(
                                *context,
                                *native_context,
                                *maybe_regexp,
                                TNode::from_t_node_string(s),
                            ),
                        ));
                    }
                };
                let if_generic_call =
                    GenerateStringPrototypeMatchAllImplClosure { this_: self.p(), context, maybe_regexp, receiver };
                {
                    rt::temp!(t, function_6);
                    rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Object>>);
                    self.maybe_call_function_at_symbol(
                        context,
                        maybe_regexp,
                        TNode::from_t_node_js_any(receiver),
                        self.isolate().factory().match_all_symbol(),
                        DescriptorIndexNameValue {
                            descriptor_index: JSRegExp::SYMBOL_MATCH_ALL_FUNCTION_DESCRIPTOR_INDEX,
                            name_root_index: RootIndex::KmatchAllSymbol,
                            expected_value_context_index: ContextField::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32,
                        },
                        {
                            *t.p().m() = rt::function!(if_regexp_call());
                            t.live()
                        },
                        {
                            t_2.p().construct(if_generic_call);
                            t_2.live()
                        },
                    );
                }
                self.goto(next);
            }
            self.bind(next);
        }
        // 3. Let S be ? ToString(O).
        let s = self.to_string_inline(context, TNode::from_t_node_js_any(receiver));
        // 4. Let rx be ? RegExpCreate(R, "g").
        let rx = regexp_asm.base_torque_generated_exported_macros_assembler.RegExpCreate(
            context,
            native_context,
            maybe_regexp,
            self.string_constant(c"g".p()),
        );
        // 5. Return ? Invoke(rx, %Symbol.matchAll%, « S »).
        let match_all_func = TNode::<Object>::from_t_node_js_any(self.get_property(
            context,
            rx,
            Handle_2::from_handle(self.isolate().factory().match_all_symbol()),
        ));
        self.return_(TNode::from_t_node_js_any(self.call_js_any_with_arg::<Object, String>(
            context,
            match_all_func,
            rx,
            s,
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStringPrototypeMatchAllImplClosure {
    pub this_: Ptr<StringPrototypeMatchAllAssembler>,
    pub context: TNode<Context>,
    pub maybe_regexp: TNode<JSAny>,
    pub receiver: TNode<JSAny>,
}

#[cfg(feature = "builtins")]
impl GenerateStringPrototypeMatchAllImplClosure {
    #[inline]
    pub unsafe fn call(&self, fn_: TNode<Object>) {
        self.this_.return_(TNode::from_t_node_js_any(self.this_.call_js_any_with_arg::<Object, JSAny>(
            self.context,
            fn_,
            self.maybe_regexp,
            self.receiver,
        )));
    }
}

#[cfg(feature = "builtins")]
impl StringPrototypeMatchAllAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        StringBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-string.prototype.matchAll
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringPrototypeMatchAllAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeMatchAllAssembler) { StringPrototypeMatchAllAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    pub unsafe fn string_to_array(
        &self,
        context: TNode<NativeContext>,
        subject_string: TNode<String>,
        subject_length: TNode<Smi>,
        limit_number: TNode<Number>,
    ) -> TNode<JSArray> {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            fill_thehole_and_call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            result_array = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        let instance_type = self.load_instance_type(TNode::from_t_node_string(subject_string));
        self.goto_if_not(
            TNode::from_t_node(self.is_one_byte_string_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            call_runtime,
            GotoHint::None,
        );
        // Try to use cached one byte characters.
        {
            let length_smi = self.select::<Smi, { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                self.tagged_is_smi(TNode::from_t_node_number(limit_number)),
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Smi>>>(rt::function!(
                        move || self.smi_min(cast!(self, limit_number, Number, Smi), subject_length)
                    ))
                    .0,
                ),
                Ptr::to(&mut rt::scoped::<function_3<TNode<Smi>>>(rt::function!(move || subject_length)).0),
                BranchHint::None,
            );
            let length = self.smi_to_int_ptr(length_smi);
            rt::object!(
                to_direct =
                    ToDirectStringAssembler::construct(self.state(), subject_string, Flags::<u32, u32, u32>::new())
            );
            to_direct.try_to_direct(call_runtime);
            // The extracted direct string may be two-byte even though the wrapping
            // string is one-byte.
            self.goto_if_not(TNode::from_t_node(to_direct.is_one_byte()), call_runtime, GotoHint::None);
            let elements = cast!(
                self,
                self.allocate_fixed_array_int_ptr_t(
                    ElementsKind::PACKED_ELEMENTS,
                    length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional_3::from_nullopt_t(NULLOPT)
                ),
                FixedArrayBase,
                FixedArray
            );
            // The allocation above may have internalized a shared subject, forwarding
            // it to a ThinString or freeing an external resource, which would leave
            // the pointer below pointing at unrelated heap data.
            to_direct.bail_if_transitioned(fill_thehole_and_call_runtime);
            // Don't allocate anything while {string_data} is live!
            let string_data = to_direct.pointer_to_data(fill_thehole_and_call_runtime);
            let string_data_offset = (*to_direct).offset();
            self.build_fast_loop(
                self.int_ptr_constant(0),
                length,
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!({
                        let elements = elements.p();
                        move |index: *mut TNode<IntPtrT>| {
                            let index = *index;
                            // TODO(jkummerow): Implement a CSA version of
                            // DisallowGarbageCollection and use that to guard
                            // ToDirectStringAssembler.pointer_to_data().
                            let char_code = self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
                                string_data.to_node_ptr(),
                                TNode::from_t_node_int_ptr_t(self.int_ptr_add(index, string_data_offset)),
                            );
                            let entry = self.string_from_single_char_code(char_code);
                            // TODO(ishell): make it possible to skip write barriers here.
                            // The single-character strings are in RO space so it should
                            // be safe to skip the write barriers.
                            self.store_fixed_array_element_t_node_object::<IntPtrT>(
                                *elements,
                                index,
                                TNode::from_t_node_string(entry),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                0,
                                CheckBounds::Always,
                            );
                        }
                    }))
                    .0,
                ),
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, context);
            result_array.assign(self.allocate_js_array_map(
                array_map,
                TNode::from_t_node_fixed_array(elements),
                length_smi,
                optional_3::from_nullopt_t(NULLOPT),
                JSArray::HEADER_SIZE,
            ));
            self.goto(done);
            self.bind(fill_thehole_and_call_runtime);
            self.fill_fixed_array_with_value(
                ElementsKind::PACKED_ELEMENTS,
                elements,
                self.int_ptr_constant(0),
                length,
                RootIndex::TheHoleValue,
            );
            self.goto(call_runtime);
        }
        self.bind(call_runtime);
        result_array.assign(cast!(
            self,
            self.call_runtime_with_2_args_2::<Object, String, Number>(
                FunctionId::StringToArray,
                TNode::from_t_node_native_context(context),
                subject_string,
                limit_number
            ),
            Object,
            JSArray
        ));
        self.goto(done);
        self.bind(done);
        result_array.value()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.split
    #[cfg(feature = "builtins")]
    pub unsafe fn StringPrototypeSplit(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-string.prototype.split
        rt::object!(assembler = StringPrototypeSplitAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringPrototypeSplit".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1785,
        );
        assembler.emit_builtin_prolog(builtin::StringPrototypeSplit);
        assembler.generate_string_prototype_split_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeSplitAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringPrototypeSplitAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringPrototypeSplitAssembler {
    pub unsafe fn generate_string_prototype_split_impl(&self) {
        let separator_arg: i32 = 0;
        let limit_arg: i32 = 1;
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc));
        let mut receiver = args.get_receiver();
        let separator = args.get_optional_argument_value_i32(separator_arg);
        let limit = args.get_optional_argument_value_i32(limit_arg);
        let mut context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1040_VALUE.p() }),
        );
        let smi_zero = self.smi_constant_i32(0);
        self.base_torque_generated_exported_macros_assembler.RequireObjectCoercible(
            TNode::from_t_node_native_context(context),
            receiver,
            c"String.prototype.split".p(),
        );
        // Redirect to splitter method if {separator} is an Object and
        // {separator[@@split]} is not undefined.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let if_regexp_call = {
                let context = context.p();
                let separator = separator.p();
                let receiver = receiver.p();
                let limit = limit.p();
                move || {
                    args.pop_and_return(self.call_builtin_with_3_args::<JSAny, JSAny, JSAny, JSAny>(
                        builtin::RegExpSplit,
                        TNode::from_t_node_native_context(*context),
                        *separator,
                        *receiver,
                        *limit,
                    ));
                }
            };
            let if_generic_call = GenerateStringPrototypeSplitImplClosure {
                args,
                this_: self.p(),
                context: context.p(),
                separator: separator.p(),
                receiver: receiver.p(),
                limit: limit.p(),
            };
            {
                rt::temp!(t, function_6);
                rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Object>>);
                self.maybe_call_function_at_symbol(
                    TNode::from_t_node_native_context(context),
                    separator,
                    TNode::from_t_node_js_any(receiver),
                    self.isolate().factory().split_symbol(),
                    DescriptorIndexNameValue {
                        descriptor_index: JSRegExp::SYMBOL_SPLIT_FUNCTION_DESCRIPTOR_INDEX,
                        name_root_index: RootIndex::KsplitSymbol,
                        expected_value_context_index: ContextField::REGEXP_SPLIT_FUNCTION_INDEX as i32,
                    },
                    {
                        *t.p().m() = rt::function!(if_regexp_call());
                        t.live()
                    },
                    {
                        t_2.p().construct(if_generic_call);
                        t_2.live()
                    },
                );
            }
            self.goto(next);
            self.bind(next);
        }
        // String and integer conversions.

        let subject_string =
            self.to_string_inline(TNode::from_t_node_native_context(context), TNode::from_t_node_js_any(receiver));
        let limit_number = self.select::<Number, { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
            self.is_undefined(
                TNode::from_t_node_js_any(limit),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1020_VALUE.p() }),
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Number>>>(rt::function!(
                    move || self.number_constant(MAX_UINT32 as f64)
                ))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Number>>>(rt::function!(move || self
                    .to_uint32(TNode::from_t_node_native_context(context), TNode::from_t_node_js_any(limit))))
                .0,
            ),
            BranchHint::None,
        );
        let separator_string =
            self.to_string_inline(TNode::from_t_node_native_context(context), TNode::from_t_node_js_any(separator));
        rt::object!(
            return_empty_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_subject_as_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Shortcut for {limit} == 0.
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_number(limit_number),
                TNode::from_t_node_smi(smi_zero),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1404_VALUE.p() }),
            )),
            return_empty_array,
            GotoHint::None,
        );
        // ECMA-262 says that if {separator} is undefined, the result should
        // be an array of size 1 containing the entire string.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_js_any(separator),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_377_VALUE.p() }),
            )),
            return_subject_as_array,
            GotoHint::None,
        );
        // If the separator string is empty then return the elements in the subject.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.smi_equal(self.load_string_length_as_smi(separator_string), smi_zero)),
                next,
                GotoHint::None,
            );
            let subject_length = self.load_string_length_as_smi(subject_string);
            self.goto_if(
                TNode::from_t_node(self.smi_equal(subject_length, smi_zero)),
                return_empty_array,
                GotoHint::None,
            );
            args.pop_and_return(TNode::from_t_node_js_array(self.string_to_array(
                context,
                subject_string,
                subject_length,
                limit_number,
            )));
            self.bind(next);
        }
        // Fast path for a separator that does not occur in the subject string.
        let first_index = cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, String, Smi>(
                builtin::StringIndexOf,
                TNode::from_t_node_native_context(context),
                subject_string,
                separator_string,
                smi_zero
            ),
            Object,
            Smi
        );
        rt::object!(
            next_split =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.smi_equal(first_index, self.smi_constant_i32(-1))),
            return_subject_as_array,
            next_split,
            BranchHint::None,
        );
        self.bind(next_split);
        let result = self.call_runtime_with_4_args_2::<JSAny, String, String, Number, Smi>(
            FunctionId::StringSplit,
            TNode::from_t_node_native_context(context),
            subject_string,
            separator_string,
            limit_number,
            first_index,
        );
        args.pop_and_return(result);
        self.bind(return_empty_array);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let native_context = self.load_native_context(TNode::from_t_node_native_context(context));
        let array_map = self.load_js_array_elements_map_elements_kind(kind, native_context);
        let length = smi_zero;
        let capacity = self.int_ptr_constant(0);
        let result = self.allocate_js_array_int_ptr_t(
            kind,
            array_map,
            capacity,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        args.pop_and_return(TNode::from_t_node_js_array(result));
        self.bind(return_subject_as_array);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let native_context = self.load_native_context(TNode::from_t_node_native_context(context));
        let array_map = self.load_js_array_elements_map_elements_kind(kind, native_context);
        let length = self.smi_constant_i32(1);
        let capacity = self.int_ptr_constant(1);
        let result = self.allocate_js_array_int_ptr_t(
            kind,
            array_map,
            capacity,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let fixed_array =
            cast!(self, self.load_elements(TNode::from_t_node_js_array(result)), FixedArrayBase, FixedArray);
        self.store_fixed_array_element_object(
            fixed_array,
            0,
            TNode::from_t_node_string(subject_string),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        args.pop_and_return(TNode::from_t_node_js_array(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStringPrototypeSplitImplClosure {
    pub args: Ptr<CodeStubArguments>,
    pub this_: Ptr<StringPrototypeSplitAssembler>,
    pub context: Ptr<TNode<NativeContext>>,
    pub separator: Ptr<TNode<JSAny>>,
    pub receiver: Ptr<TNode<JSAny>>,
    pub limit: Ptr<TNode<JSAny>>,
}

#[cfg(feature = "builtins")]
impl GenerateStringPrototypeSplitImplClosure {
    #[inline]
    pub unsafe fn call(&self, fn_: TNode<Object>) {
        self.args.pop_and_return(self.this_.call_js_any_with_2_args::<Object, JSAny>(
            TNode::from_t_node_native_context(*self.context),
            fn_,
            *self.separator,
            *self.receiver,
            *self.limit,
        ));
    }
}

#[cfg(feature = "builtins")]
impl StringPrototypeSplitAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        StringBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-string.prototype.split
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringPrototypeSplitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeSplitAssembler) { StringPrototypeSplitAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn StringSubstring(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringSubstringAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringSubstring".p(),
            c"../../src/builtins/builtins-string-gen.cc".p(),
            1904,
        );
        assembler.emit_builtin_prolog(builtin::StringSubstring);
        assembler.generate_string_substring_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSubstringAssembler {
    pub base: StringBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(StringSubstringAssembler, base: StringBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl StringSubstringAssembler {
    pub unsafe fn generate_string_substring_impl(&self) {
        let string = self.parameter(
            StringSubstringDescriptorParameterIndices::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1665_VALUE.p() }),
        );
        let from = self.unchecked_parameter(StringSubstringDescriptorParameterIndices::From);
        let to = self.unchecked_parameter(StringSubstringDescriptorParameterIndices::To);
        self.return_(TNode::from_t_node_string(self.sub_string_int_ptr_t(string, from, to)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { StringBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for StringSubstringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringSubstringAssembler) { StringSubstringAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    /// Return the |word32| codepoint at {index}. Supports SeqStrings and
    /// ExternalStrings.
    /// TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn load_surrogate_pair_at(
        &self,
        string: TNode<String>,
        length: TNode<IntPtrT>,
        index: TNode<IntPtrT>,
        encoding: UnicodeEncoding,
    ) -> TNode<Int32T> {
        rt::object!(
            handle_surrogate_pair =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_result = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_trail = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        var_result.assign(TNode::<Int32T>::from_t_node_uint16_t(
            self.string_char_code_at(string, self.unsigned_word_t(TNode::from_t_node_int_ptr_t(index))),
        ));
        var_trail.assign(self.int32_constant(0));
        self.goto_if(
            TNode::from_t_node(self.word32_not_equal(
                TNode::from_t_node_int32_t(self.word32_and(var_result.value(), self.int32_constant(0xFC00))),
                TNode::from_t_node_int32_t(self.int32_constant(0xD800)),
            )),
            return_result,
            GotoHint::None,
        );
        let next_index = self.int_ptr_add(index, self.int_ptr_constant(1));
        self.goto_if_not(
            TNode::from_t_node(
                self.int_ptr_less_than(TNode::from_t_node_int_ptr_t(next_index), TNode::from_t_node_int_ptr_t(length)),
            ),
            return_result,
            GotoHint::None,
        );
        var_trail.assign(TNode::<Int32T>::from_t_node_uint16_t(
            self.string_char_code_at(string, self.unsigned_word_t(TNode::from_t_node_int_ptr_t(next_index))),
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.word32_and(var_trail.value(), self.int32_constant(0xFC00))),
                TNode::from_t_node_int32_t(self.int32_constant(0xDC00)),
            )),
            handle_surrogate_pair,
            return_result,
            BranchHint::None,
        );
        self.bind(handle_surrogate_pair);
        let lead = var_result.value();
        let trail = var_trail.value();
        // Check that this path is only taken if a surrogate pair is found
        match encoding {
            UnicodeEncoding::UTF16 => {
                // Need to swap the order for big-endian platforms
                var_result.assign(self.word32_or(self.word32_shl(trail, self.int32_constant(16)), lead));
            }
            UnicodeEncoding::UTF32 => {
                // Convert UTF16 surrogate pair into |word32| code point, encoded as
                // UTF32.
                let surrogate_offset = self.int32_constant(0x10000 - (0xD800 << 10) - 0xDC00);
                // (lead << 10) + trail + SURROGATE_OFFSET
                var_result.assign(self.int32_add(
                    self.word32_shl(lead, self.int32_constant(10)),
                    self.int32_add(trail, surrogate_offset),
                ));
            }
        }
        self.goto(return_result);
        self.bind(return_result);
        var_result.value()
    }

    pub unsafe fn has_unpaired_surrogate(
        &self,
        string: TNode<String>,
        if_indirect: Ptr<CodeAssemblerLabel>,
    ) -> TNode<BoolT> {
        let instance_type = self.load_instance_type(TNode::from_t_node_string(string));
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.word32_and(
                    TNode::from_t_node_uint16_t(instance_type),
                    self.int32_constant((IS_INDIRECT_STRING_MASK | UNCACHED_EXTERNAL_STRING_MASK) as i32),
                )),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_indirect,
            GotoHint::None,
        );
        let string_data = self.direct_string_data(string, TNode::from_t_node_uint16_t(instance_type));
        let length = self.load_string_length_as_word(string);
        let has_unpaired_surrogate = self.external_constant(ExternalReference::has_unpaired_surrogate());
        self.unchecked_cast::<BoolT>(self.call_c_function_with_2_cargs::<RawPtrT, IntPtrT>(
            has_unpaired_surrogate.to_node_ptr(),
            optional_3::from_value(MachineType::Uint32()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                string_data,
            ),
            make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::IntPtr(),
                length,
            ),
        ))
    }

    pub unsafe fn replace_unpaired_surrogates(
        &self,
        source: TNode<String>,
        dest: TNode<String>,
        if_indirect: Ptr<CodeAssemblerLabel>,
    ) {
        let source_instance_type = self.load_instance_type(TNode::from_t_node_string(source));
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.word32_and(
                    TNode::from_t_node_uint16_t(source_instance_type),
                    self.int32_constant((IS_INDIRECT_STRING_MASK | UNCACHED_EXTERNAL_STRING_MASK) as i32),
                )),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_indirect,
            GotoHint::None,
        );
        let source_data = self.direct_string_data(source, TNode::from_t_node_uint16_t(source_instance_type));
        // The destination string is a freshly allocated TwoByteSeqString, and so is
        // always direct.
        let dest_data = self.direct_string_data(
            dest,
            TNode::from_t_node_int32_t(self.int32_constant(instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32)),
        );
        let length = self.load_string_length_as_word(source);
        let replace_unpaired_surrogates = self.external_constant(ExternalReference::replace_unpaired_surrogates());
        self.call_c_function_with_3_cargs::<RawPtrT, RawPtrT, IntPtrT>(
            replace_unpaired_surrogates.to_node_ptr(),
            optional_3::from_value(MachineType::Pointer()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                source_data,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                dest_data,
            ),
            make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::IntPtr(),
                length,
            ),
        );
    }

    pub unsafe fn branch_if_string_primitive_with_no_custom_iteration(
        &self,
        object: TNode<JSAnyNotSmi>,
        if_true: Ptr<CodeAssemblerLabel>,
        if_false: Ptr<CodeAssemblerLabel>,
    ) {
        self.goto_if_not(
            TNode::from_t_node(self.is_string(TNode::from_t_node_js_any_not_smi(object))),
            if_false,
            GotoHint::None,
        );
        // Check that the String iterator hasn't been modified in a way that would
        // affect iteration.
        let protector_cell = self.string_iterator_protector_constant();
        rt::dcheck!(is_property_cell_heap_object(
            CodeAssembler::isolate(self).heap_mut().string_iterator_protector().base
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(self.load_object_field(
                    TNode::from_t_node_property_cell(protector_cell),
                    offset_of!(PropertyCell, value) as i32,
                )),
                TNode::from_t_node_smi(self.smi_constant_i32(Protectors::PROTECTOR_VALID)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_703_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
    }
}

pub trait CopyStringCharactersValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyStringCharactersClosure<T> {
    pub type_: Ptr<MachineType>,
    pub from_string: Ptr<TNode<T>>,
    pub this_: Ptr<StringBuiltinsAssembler>,
    pub rep: Ptr<MachineRepresentation>,
    pub to_string: Ptr<TNode<String>>,
    pub index_same: Ptr<bool>,
    pub current_to_offset: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
    pub to_increment: Ptr<i32>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "builtins")]
impl<T: Copy> CopyStringCharactersClosure<T> {
    #[inline]
    pub unsafe fn call(&self, offset: TNode<IntPtrT>) {
        let value =
            self.this_.load_machine_type_with_offset(*self.type_, self.from_string.to_node_ptr(), offset.to_node_ptr());
        self.this_.store_no_write_barrier_with_value(
            *self.rep,
            self.to_string.to_node_ptr(),
            (if *self.index_same { offset } else { self.current_to_offset.value() }).to_node_ptr(),
            value,
        );
        if !*self.index_same {
            self.this_.increment::<IntPtrT>(self.current_to_offset, *self.to_increment);
        }
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocAndCopyStringCharactersClosure<T> {
    pub from: Ptr<TNode<T>>,
    pub this_: Ptr<StringBuiltinsAssembler>,
    pub var_bits: Ptr<TypedCodeAssemblerVariable<Uint32T>>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "builtins")]
impl<T: Copy> AllocAndCopyStringCharactersClosure<T> {
    #[inline]
    pub unsafe fn call(&self, offset: TNode<IntPtrT>) {
        let c = TNode::<Uint32T>::from_t_node_uint16_t(self.this_.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
            self.from.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(offset),
        ));
        self.var_bits.assign(self.this_.word32_or_uint32_t(self.var_bits.value(), c));
    }
}

#[cfg(feature = "builtins")]
impl StringBuiltinsAssembler {
    /// Return a new string object which holds a substring containing the range
    /// [from,to[ of string.
    /// TODO(v8:9880): Fix implementation to use UintPtrT arguments and drop
    /// IntPtrT version once all callers use UintPtrT version.
    /// TODO(v8:9880): Use UintPtrT here.
    pub unsafe fn sub_string_int_ptr_t(
        &self,
        string: TNode<String>,
        from: TNode<IntPtrT>,
        to: TNode<IntPtrT>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            to_direct = ToDirectStringAssembler::construct(self.state(), string, Flags::<u32, u32, u32>::new())
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let substr_length = self.int_ptr_sub(to, from);
        let string_length = self.load_string_length_as_word(string);
        // Begin dispatching based on substring length.

        rt::object!(
            original_string_or_invalid_length =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(substr_length),
                TNode::from_t_node_int_ptr_t(string_length),
            )),
            original_string_or_invalid_length,
            GotoHint::None,
        );
        // A real substring (substr_length < string_length).
        rt::object!(
            empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(substr_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            empty,
            GotoHint::None,
        );
        rt::object!(
            single_char =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(substr_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)),
            )),
            single_char,
            GotoHint::None,
        );
        // Deal with different string types: update the index if necessary
        // and extract the underlying string.

        let direct_string = to_direct.try_to_direct(runtime);
        let offset = self.int_ptr_add(from, (*to_direct).offset());
        let is_one_byte = to_direct.is_one_byte();
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        rt::object!(
            external_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        if FlagValues::STRING_SLICES.to_value() {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // Short slice.  Copy instead of slicing.
            self.goto_if(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(substr_length),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(SlicedString::MIN_LENGTH as isize)),
                )),
                next,
                GotoHint::None,
            );
            // Allocate new sliced string.
            rt::object!(
                one_byte_slice =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                two_byte_slice =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(TNode::from_t_node(is_one_byte), one_byte_slice, two_byte_slice, BranchHint::None);
            self.bind(one_byte_slice);
            var_result.assign(self.allocate_sliced_one_byte_string(
                self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(substr_length))),
                direct_string,
                self.smi_tag(offset),
            ));
            self.goto(end);
            self.bind(two_byte_slice);
            var_result.assign(self.allocate_sliced_two_byte_string(
                self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(substr_length))),
                direct_string,
                self.smi_tag(offset),
            ));
            self.goto(end);
            self.bind(next);
        }
        // The subject string can only be external or sequential string of either
        // encoding at this point.
        self.goto_if(
            TNode::<IntegralT>::from_t_node_word32_t(to_direct.is_external()),
            external_string,
            GotoHint::None,
        );
        var_result.assign(self.alloc_and_copy_string_characters_string(
            direct_string,
            direct_string,
            is_one_byte,
            offset,
            substr_length,
            runtime,
        ));
        self.goto(end);
        // Handle external string.
        self.bind(external_string);
        let fake_sequential_string = to_direct.pointer_to_string(runtime);
        var_result.assign(self.alloc_and_copy_string_characters_raw_ptr_t(
            fake_sequential_string,
            direct_string,
            is_one_byte,
            offset,
            substr_length,
            runtime,
        ));
        self.goto(end);
        self.bind(empty);
        var_result.assign(TNode::<String>::from_t_node_internalized_string_read_only(self.empty_string_constant()));
        self.goto(end);
        // Substrings of length 1 are generated through CharCodeAt and FromCharCode.
        self.bind(single_char);
        let char_code = self.string_char_code_at(string, self.unsigned_word_t(TNode::from_t_node_int_ptr_t(from)));
        var_result.assign(self.string_from_single_char_code_uint16_t(char_code));
        self.goto(end);
        self.bind(original_string_or_invalid_length);
        // Equal length - check if {from, to} == {0, str.length}.
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(from),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            runtime,
            GotoHint::None,
        );
        // Return the original string (substr_length == string_length).
        var_result.assign(string);
        self.goto(end);
        // Fall back to a runtime call.
        self.bind(runtime);
        var_result.assign(cast!(
            self,
            self.call_runtime_with_3_args_2::<String, Smi, Smi>(
                FunctionId::StringSubstring,
                TNode::from_t_node_smi(self.no_context_constant()),
                string,
                self.smi_tag(from),
                self.smi_tag(to)
            ),
            Object,
            String
        ));
        self.goto(end);
        self.bind(end);
        var_result.value()
    }
}
