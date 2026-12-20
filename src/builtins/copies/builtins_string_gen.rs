// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string-gen.cc

use std::marker::PhantomData;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
};
use crate::src::builtins::builtins_string_gen::{
    AllocAndCopyStringCharactersClosure, StringAddNoMapCheckAssembler, StringBuiltinsAssembler, StringCompareAssembler,
    StringEqualAssembler, StringFromCharCodeAssembler, StringFromCodePointAtAssembler, StringGreaterThanAssembler,
    StringGreaterThanOrEqualAssembler, StringLessThanAssembler, StringLessThanOrEqualAssembler,
    StringPrototypeSplitAssembler, StringSubstringAssembler, WasmJSStringEqualAssembler,
    WasmStringAddNoMapCheckAssembler, WasmStringCompareAssembler,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, IndexAdvanceMode};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_16, ArrayIncludesHoleyDoublesDescriptorParameterIndices_32,
    CompareNoContextDescriptorParameterIndices, StringAtAsStringDescriptorParameterIndices,
    StringEqualDescriptorParameterIndices, StringSubstringDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_bytes};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, MachineTypeOf, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_STRING,
    RawPtrT, TNode, Uint16T, Uint32T, Uint64T, Uint8T, Word64T,
};
use crate::src::common::globals::{BranchHint, GotoHint, TAGGED_SIZE};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerVariable, TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String, StringEncoding};
use crate::src::objects::union::Union;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;

impl StringAddNoMapCheckAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_16,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_16,
    ) -> TNode<Union<Smi, Context>> {
        CodeAssembler::unchecked_parameter::<Union<Smi, Context>>(
            &raw mut (*this).base.base.base_code_assembler,
            index as i32,
        )
    }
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
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_done,
            GotoHint::None,
        );
        let chunk_size = TAGGED_SIZE;
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(lhs_chunk),
                    TNode::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::assign(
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
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, chunk_loop);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
                TNode::from_t_node_int_ptr_t(end),
            )),
            if_done,
            GotoHint::None,
        );
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(lhs_chunk),
                    TNode::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::assign(
            var_offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, chunk_size as isize),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, chunk_loop);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, char_loop);
        {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
                    TNode::from_t_node_int_ptr_t(end),
                )),
                if_done,
                GotoHint::None,
            );
            let lhs_char = CodeAssembler::load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            let rhs_char = CodeAssembler::load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            rt::object!(
                if_charsdiffer = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint8_t(lhs_char),
                    TNode::from_t_node_uint8_t(rhs_char),
                )),
                if_charsdiffer,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(
                var_offset,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, char_size as isize),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, char_loop);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_charsdiffer);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::uint32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint8_t(lhs_char),
                    TNode::from_t_node_uint8_t(rhs_char),
                )),
                if_less,
                if_greater,
                BranchHint::None,
            );
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(lhs_length),
                TNode::from_t_node_int_ptr_t(rhs_length),
            )),
            if_equal,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(lhs_length),
                TNode::from_t_node_int_ptr_t(rhs_length),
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
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_done,
            GotoHint::None,
        );
        let chunk_size = TAGGED_SIZE;
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(lhs_chunk),
                    TNode::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    begin_offset as isize,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::assign(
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
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, chunk_loop);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
                TNode::from_t_node_int_ptr_t(end),
            )),
            if_done,
            GotoHint::None,
        );
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(lhs_chunk),
                    TNode::from_t_node_uint32_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            let rhs_chunk = CodeAssembler::load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word64_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        TypedCodeAssemblerVariable::assign(
            var_offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, chunk_size as isize),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, chunk_loop);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, char_loop);
        {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
                    TNode::from_t_node_int_ptr_t(end),
                )),
                if_done,
                GotoHint::None,
            );
            let lhs_char = CodeAssembler::load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                &raw mut (*this).base.base_code_assembler,
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            let rhs_char = CodeAssembler::load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                &raw mut (*this).base.base_code_assembler,
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset)),
            );
            rt::object!(
                if_charsdiffer = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint16_t(lhs_char),
                    TNode::from_t_node_uint16_t(rhs_char),
                )),
                if_charsdiffer,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(
                var_offset,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_offset),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, char_size as isize),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, char_loop);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_charsdiffer);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::uint32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint16_t(lhs_char),
                    TNode::from_t_node_uint16_t(rhs_char),
                )),
                if_less,
                if_greater,
                BranchHint::None,
            );
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(lhs_length),
                TNode::from_t_node_int_ptr_t(rhs_length),
            )),
            if_equal,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(lhs_length),
                TNode::from_t_node_int_ptr_t(rhs_length),
            )),
            if_less,
            if_greater,
            BranchHint::None,
        );
    }
}

impl StringEqualAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringEqualDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: StringEqualDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl StringLessThanAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl StringLessThanOrEqualAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl StringGreaterThanAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl StringCompareAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl StringGreaterThanOrEqualAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl WasmJSStringEqualAssembler {
    /// Duplicate of string builtins for wasm. The only difference is that these
    /// builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
    /// instrumented to check if they are running on a secondary stack and switch
    /// back to the central stack before calling a runtime function or a JS builtin
    /// if needed.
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
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
}

impl WasmStringAddNoMapCheckAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_32,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_32,
    ) -> TNode<Union<Smi, Context>> {
        CodeAssembler::unchecked_parameter::<Union<Smi, Context>>(
            &raw mut (*this).base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl WasmStringCompareAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl StringFromCodePointAtAssembler {
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringAtAsStringDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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

impl StringFromCharCodeAssembler {
    // -----------------------------------------------------------------------------
    // ES6 section 21.1 String Objects

    /// https://tc39.es/ecma262/#sec-string.fromcharcode
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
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
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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

impl StringPrototypeSplitAssembler {
    /// https://tc39.es/ecma262/#sec-string.prototype.split
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
        loc: SourceLocation,
    ) -> TNode<NativeContext> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::parameter::<NativeContext>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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

impl StringSubstringAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: StringSubstringDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: StringSubstringDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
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
        if_bailout: *mut CodeAssemblerLabel,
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
        let tagged_source = &raw mut tagged_source;
        let bail_if_source_transitioned = move || {
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_external_string_map(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        TNode::from_t_node_string(*tagged_source),
                    ),
                )),
                if_bailout,
                GotoHint::None,
            );
        };
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            BranchHint::None,
        );
        // The subject string is a sequential one-byte string.
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, one_byte_sequential);
        let result = TNode::<String>::from_t_node_seq_one_byte_string(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        bail_if_source_transitioned();
        Self::copy_string_characters(
            this,
            from,
            result,
            from_index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
            character_count,
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::ONE_BYTE_ENCODING,
        );
        TypedCodeAssemblerVariable::assign(var_result, result);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // The subject string is a sequential two-byte string.
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::element_offset_from_index(
                this as *mut CodeStubAssembler,
                from_index,
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            let end_offset = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                start_offset,
                CodeStubAssembler::element_offset_from_index(
                    this as *mut CodeStubAssembler,
                    character_count,
                    ElementsKind::UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base_code_assembler,
                end_offset,
                CodeStubAssembler::element_offset_from_index(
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
                TNode::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(start_offset),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, first_loop);
            let chunk = CodeAssembler::raw_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                raw_from,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_cursor),
            );
            let c1 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load::<Uint16T, MachineTypeOf<Uint16T>>(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
            ));
            let c2 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    2,
                )),
            ));
            let mut bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, c1, c2);
            let c3 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    4,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c3);
            let c4 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    6,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c4);
            let c5 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    8,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c5);
            let c6 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    10,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c6);
            let c7 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    12,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c7);
            let c8 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    14,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c8);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(bits),
                    TNode::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0xFF,
                    )),
                )),
                twobyte,
                GotoHint::None,
            );
            CodeStubAssembler::increment(this as *mut CodeStubAssembler, var_cursor, (8 * size_of::<u16>()) as i32);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_cursor)),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, second_loop);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_bits = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 0),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[var_bits as *mut CodeAssemblerVariable]),
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                one_char_loop = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    AllocAndCopyStringCharactersClosure<RawPtrT>,
                >(AllocAndCopyStringCharactersClosure::<RawPtrT> {
                    from: &raw mut from,
                    this_: this,
                    var_bits,
                    _of: PhantomData
                })
            );
            CodeStubAssembler::build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable(
                this as *mut CodeStubAssembler,
                &raw const vars,
                var_cursor,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(TypedCodeAssemblerVariable::value(var_bits)),
                    TNode::from_t_node_uint32_t(CodeAssembler::uint32_constant(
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
                        TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            bail_if_source_transitioned();
            Self::copy_string_characters(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, twobyte);
            let result = TNode::<String>::from_t_node_seq_two_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            bail_if_source_transitioned();
            Self::copy_string_characters(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::value(var_result)
    }

    pub unsafe fn alloc_and_copy_string_characters_string(
        this: *mut Self,
        mut from: TNode<String>,
        mut tagged_source: TNode<String>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        if_bailout: *mut CodeAssemblerLabel,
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
        let tagged_source = &raw mut tagged_source;
        let bail_if_source_transitioned = move || {
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_sequential_string(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_string(*tagged_source),
                )),
                if_bailout,
                GotoHint::None,
            );
        };
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            BranchHint::None,
        );
        // The subject string is a sequential one-byte string.
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, one_byte_sequential);
        let result = TNode::<String>::from_t_node_seq_one_byte_string(
            TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqOneByteString(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                        this as *mut CodeStubAssembler,
                        character_count,
                    )),
                ),
            ),
        );
        bail_if_source_transitioned();
        Self::copy_string_characters(
            this,
            from,
            result,
            from_index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
            character_count,
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::ONE_BYTE_ENCODING,
        );
        TypedCodeAssemblerVariable::assign(var_result, result);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        // The subject string is a sequential two-byte string.
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = CodeStubAssembler::element_offset_from_index(
                this as *mut CodeStubAssembler,
                from_index,
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            let end_offset = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                start_offset,
                CodeStubAssembler::element_offset_from_index(
                    this as *mut CodeStubAssembler,
                    character_count,
                    ElementsKind::UINT16_ELEMENTS,
                    0,
                ),
            );
            let eight_char_loop_end = CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base_code_assembler,
                end_offset,
                CodeStubAssembler::element_offset_from_index(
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
                    TNode::from_t_node_string(from),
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
                TNode::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(start_offset),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, first_loop);
            let chunk = CodeAssembler::raw_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                raw_from,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_cursor),
            );
            let c1 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load::<Uint16T, MachineTypeOf<Uint16T>>(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
            ));
            let c2 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    2,
                )),
            ));
            let mut bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, c1, c2);
            let c3 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    4,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c3);
            let c4 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    6,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c4);
            let c5 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    8,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c5);
            let c6 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    10,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c6);
            let c7 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    12,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c7);
            let c8 = TNode::<Uint32T>::from_t_node_uint16_t(CodeAssembler::load_with_offset::<
                Uint16T,
                MachineTypeOf<Uint16T>,
            >(
                &raw mut (*this).base.base_code_assembler,
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    14,
                )),
            ));
            bits = CodeAssembler::word32_or_uint32_t(&raw mut (*this).base.base_code_assembler, bits, c8);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(bits),
                    TNode::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0xFF,
                    )),
                )),
                twobyte,
                GotoHint::None,
            );
            CodeStubAssembler::increment(this as *mut CodeStubAssembler, var_cursor, (8 * size_of::<u16>()) as i32);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_cursor)),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, second_loop);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_bits = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 0),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[var_bits as *mut CodeAssemblerVariable]),
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                one_char_loop = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    AllocAndCopyStringCharactersClosure<String>,
                >(AllocAndCopyStringCharactersClosure::<String> {
                    from: &raw mut from,
                    this_: this,
                    var_bits,
                    _of: PhantomData
                })
            );
            CodeStubAssembler::build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable(
                this as *mut CodeStubAssembler,
                &raw const vars,
                var_cursor,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_cursor),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::from_t_node_uint32_t(TypedCodeAssemblerVariable::value(var_bits)),
                    TNode::from_t_node_uint32_t(CodeAssembler::uint32_constant(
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
                        TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            bail_if_source_transitioned();
            Self::copy_string_characters(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, twobyte);
            let result = TNode::<String>::from_t_node_seq_two_byte_string(
                TorqueGeneratedExportedMacrosAssembler::AllocateNonEmptySeqTwoByteString(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    CodeAssembler::unsigned(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                            this as *mut CodeStubAssembler,
                            character_count,
                        )),
                    ),
                ),
            );
            bail_if_source_transitioned();
            Self::copy_string_characters(
                this,
                from,
                result,
                from_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            TypedCodeAssemblerVariable::assign(var_result, result);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::value(var_result)
    }
}
