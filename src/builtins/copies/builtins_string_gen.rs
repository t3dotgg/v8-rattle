// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string-gen.cc

use std::marker::PhantomData;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
};
use crate::src::builtins::builtins_string_gen::{
    AllocAndCopyStringCharactersClosure, CHARACTERS_OFFSET, MAX_SHORT_STRING_LENGTH, StringAddNoMapCheckAssembler,
    StringBuiltinsAssembler, StringCompareAssembler, StringEqualAssembler, StringFromCharCodeAssembler,
    StringFromCodePointAtAssembler, StringGreaterThanAssembler, StringGreaterThanOrEqualAssembler,
    StringLessThanAssembler, StringLessThanOrEqualAssembler, StringPrototypeSplitAssembler, StringSubstringAssembler,
    WasmJSStringEqualAssembler, WasmStringAddNoMapCheckAssembler, WasmStringCompareAssembler,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, IndexAdvanceMode};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_16, ArrayIncludesHoleyDoublesDescriptorParameterIndices_35,
    CompareNoContextDescriptorParameterIndices, StringAtAsStringDescriptorParameterIndices,
    StringEqualDescriptorParameterIndices, StringSubstringDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_bytes};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, MachineTypeOf, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_STRING,
    RawPtrT, TNode, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word64T,
};
use crate::src::common::globals::{BITS_PER_BYTE, BITS_PER_BYTE_LOG2, BranchHint, GotoHint, INT64_SIZE, TAGGED_SIZE};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable,
};
use crate::src::flags::flags::FlagValues;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String, StringEncoding};
use crate::src::objects::union::Union;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::{Place as _, Ptr, Text as _};

impl StringAddNoMapCheckAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_16,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_16,
    ) -> TNode<Union<Smi, Context>> {
        CodeAssembler::unchecked_parameter::<Union<Smi, Context>>(self, index as i32)
    }
}

impl StringBuiltinsAssembler {
    pub unsafe fn generate_seq_string_relational_comparison_seq_one_byte_string(
        &self,
        lhs: TNode<String>,
        rhs: TNode<String>,
        if_less: Ptr<CodeAssemblerLabel>,
        if_equal: Ptr<CodeAssemblerLabel>,
        if_greater: Ptr<CodeAssemblerLabel>,
    ) {
        let lhs_length = self.load_string_length_as_word(lhs);
        let rhs_length = self.load_string_length_as_word(rhs);
        let length = self.int_ptr_min(lhs_length, rhs_length);
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        let begin_offset: i32 = 11;
        let begin = self.int_ptr_constant(begin_offset as isize);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(begin, self.base_code_assembler.p())
        );
        rt::object!(
            chunk_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_offset.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            char_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_offset.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let char_size: i32 = 1;
        let end = self.int_ptr_add(begin, length);
        // Unrolled first iteration.
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_done,
            GotoHint::None,
        );
        let chunk_size = TAGGED_SIZE;
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            let rhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            self.goto_if(
                TNode::from_t_node(
                    self.word32_not_equal(
                        TNode::from_t_node_uint32_t(lhs_chunk),
                        TNode::from_t_node_uint32_t(rhs_chunk),
                    ),
                ),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            let rhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            self.goto_if(
                TNode::from_t_node(self.word64_not_equal(
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        var_offset.assign(self.int_ptr_constant(
            SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG).wrapping_add(chunk_size) as isize,
        ));
        self.goto(chunk_loop);
        // Try skipping over chunks of CHUNK_SIZE identical characters.
        // This depends on padding (between strings' lengths and the actual end
        // of the heap object) being zeroed out.
        self.bind(chunk_loop);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(var_offset.value()),
                TNode::from_t_node_int_ptr_t(end),
            )),
            if_done,
            GotoHint::None,
        );
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            let rhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            self.goto_if(
                TNode::from_t_node(
                    self.word32_not_equal(
                        TNode::from_t_node_uint32_t(lhs_chunk),
                        TNode::from_t_node_uint32_t(rhs_chunk),
                    ),
                ),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            let rhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            self.goto_if(
                TNode::from_t_node(self.word64_not_equal(
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        var_offset.assign(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(chunk_size as isize)));
        self.goto(chunk_loop);
        self.bind(char_loop);
        {
            self.goto_if(
                TNode::from_t_node(
                    self.word_equal(
                        TNode::from_t_node_int_ptr_t(var_offset.value()),
                        TNode::from_t_node_int_ptr_t(end),
                    ),
                ),
                if_done,
                GotoHint::None,
            );
            let lhs_char = self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            let rhs_char = self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            rt::object!(
                if_charsdiffer =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(
                    self.word32_not_equal(TNode::from_t_node_uint8_t(lhs_char), TNode::from_t_node_uint8_t(rhs_char)),
                ),
                if_charsdiffer,
                GotoHint::None,
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(char_size as isize)));
            self.goto(char_loop);
            self.bind(if_charsdiffer);
            self.branch_integral_t(
                TNode::from_t_node(
                    self.uint32_less_than(TNode::from_t_node_uint8_t(lhs_char), TNode::from_t_node_uint8_t(rhs_char)),
                ),
                if_less,
                if_greater,
                BranchHint::None,
            );
        }
        self.bind(if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        self.goto_if(
            TNode::from_t_node(
                self.int_ptr_equal(TNode::from_t_node_int_ptr_t(lhs_length), TNode::from_t_node_int_ptr_t(rhs_length)),
            ),
            if_equal,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(lhs_length),
                    TNode::from_t_node_int_ptr_t(rhs_length),
                ),
            ),
            if_less,
            if_greater,
            BranchHint::None,
        );
    }

    pub unsafe fn generate_seq_string_relational_comparison_seq_two_byte_string(
        &self,
        lhs: TNode<String>,
        rhs: TNode<String>,
        if_less: Ptr<CodeAssemblerLabel>,
        if_equal: Ptr<CodeAssemblerLabel>,
        if_greater: Ptr<CodeAssemblerLabel>,
    ) {
        let lhs_length = self.load_string_length_as_word(lhs);
        let rhs_length = self.load_string_length_as_word(rhs);
        let length = self.int_ptr_min(lhs_length, rhs_length);
        // Loop over the {lhs} and {rhs} strings to see if they are equal.
        let begin_offset: i32 = 11;
        let begin = self.int_ptr_constant(begin_offset as isize);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(begin, self.base_code_assembler.p())
        );
        rt::object!(
            chunk_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_offset.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            char_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_offset.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let char_size: i32 = 2;
        let end = self.int_ptr_add(begin, self.int_ptr_add(length, length));
        // Unrolled first iteration.
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_done,
            GotoHint::None,
        );
        let chunk_size = TAGGED_SIZE;
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            let rhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            self.goto_if(
                TNode::from_t_node(
                    self.word32_not_equal(
                        TNode::from_t_node_uint32_t(lhs_chunk),
                        TNode::from_t_node_uint32_t(rhs_chunk),
                    ),
                ),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            let rhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(begin_offset as isize)),
            );
            self.goto_if(
                TNode::from_t_node(self.word64_not_equal(
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        var_offset.assign(self.int_ptr_constant(
            SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG).wrapping_add(chunk_size) as isize,
        ));
        self.goto(chunk_loop);
        // Try skipping over chunks of CHUNK_SIZE identical characters.
        // This depends on padding (between strings' lengths and the actual end
        // of the heap object) being zeroed out.
        self.bind(chunk_loop);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(var_offset.value()),
                TNode::from_t_node_int_ptr_t(end),
            )),
            if_done,
            GotoHint::None,
        );
        if chunk_size == element_size_in_bytes(MachineRepresentation::Word32) {
            let lhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            let rhs_chunk = self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            self.goto_if(
                TNode::from_t_node(
                    self.word32_not_equal(
                        TNode::from_t_node_uint32_t(lhs_chunk),
                        TNode::from_t_node_uint32_t(rhs_chunk),
                    ),
                ),
                char_loop,
                GotoHint::None,
            );
        } else {
            let lhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            let rhs_chunk = self.load_with_offset::<Uint64T, MachineTypeOf<Uint64T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            self.goto_if(
                TNode::from_t_node(self.word64_not_equal(
                    TNode::<Word64T>::from_t_node_uint64_t(lhs_chunk),
                    TNode::<Word64T>::from_t_node_uint64_t(rhs_chunk),
                )),
                char_loop,
                GotoHint::None,
            );
        }
        var_offset.assign(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(chunk_size as isize)));
        self.goto(chunk_loop);
        self.bind(char_loop);
        {
            self.goto_if(
                TNode::from_t_node(
                    self.word_equal(
                        TNode::from_t_node_int_ptr_t(var_offset.value()),
                        TNode::from_t_node_int_ptr_t(end),
                    ),
                ),
                if_done,
                GotoHint::None,
            );
            let lhs_char = self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                lhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            let rhs_char = self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                rhs.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(var_offset.value()),
            );
            rt::object!(
                if_charsdiffer =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(
                    self.word32_not_equal(TNode::from_t_node_uint16_t(lhs_char), TNode::from_t_node_uint16_t(rhs_char)),
                ),
                if_charsdiffer,
                GotoHint::None,
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(char_size as isize)));
            self.goto(char_loop);
            self.bind(if_charsdiffer);
            self.branch_integral_t(
                TNode::from_t_node(
                    self.uint32_less_than(TNode::from_t_node_uint16_t(lhs_char), TNode::from_t_node_uint16_t(rhs_char)),
                ),
                if_less,
                if_greater,
                BranchHint::None,
            );
        }
        self.bind(if_done);
        // All characters up to the min length are equal, decide based on
        // string length.
        self.goto_if(
            TNode::from_t_node(
                self.int_ptr_equal(TNode::from_t_node_int_ptr_t(lhs_length), TNode::from_t_node_int_ptr_t(rhs_length)),
            ),
            if_equal,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(lhs_length),
                    TNode::from_t_node_int_ptr_t(rhs_length),
                ),
            ),
            if_less,
            if_greater,
            BranchHint::None,
        );
    }
}

impl StringEqualAssembler {
    #[inline]
    pub unsafe fn parameter(&self, index: StringEqualDescriptorParameterIndices, loc: SourceLocation) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: StringEqualDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl StringLessThanAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl StringLessThanOrEqualAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl StringGreaterThanAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl StringCompareAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl StringGreaterThanOrEqualAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl WasmJSStringEqualAssembler {
    /// Duplicate of string builtins for wasm. The only difference is that these
    /// builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
    /// instrumented to check if they are running on a secondary stack and switch
    /// back to the central stack before calling a runtime function or a JS builtin
    /// if needed.
    #[inline]
    pub unsafe fn parameter(&self, index: StringEqualDescriptorParameterIndices, loc: SourceLocation) -> TNode<String> {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: StringEqualDescriptorParameterIndices) -> TNode<IntPtrT> {
        // Duplicate of string builtins for wasm. The only difference is that these
        // builtins are listed in WASM_BUILTIN_LIST. Builtins in this list are
        // instrumented to check if they are running on a secondary stack and switch
        // back to the central stack before calling a runtime function or a JS builtin
        // if needed.
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl WasmStringAddNoMapCheckAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_35,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_35,
    ) -> TNode<Union<Smi, Context>> {
        CodeAssembler::unchecked_parameter::<Union<Smi, Context>>(self, index as i32)
    }
}

impl WasmStringCompareAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl StringFromCodePointAtAssembler {
    /// NOTE: This needs to be kept in sync with the Turboshaft implementation in
    /// `builtins-string-tsa.cc`.
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: StringAtAsStringDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: StringAtAsStringDescriptorParameterIndices) -> TNode<IntPtrT> {
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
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
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117,
    ) -> TNode<Int32T> {
        // -----------------------------------------------------------------------------
        // ES6 section 21.1 String Objects

        // https://tc39.es/ecma262/#sec-string.fromcharcode
        // NOTE: This needs to be kept in sync with the Turboshaft implementation in
        // `builtins-string-tsa.cc`.
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl StringPrototypeSplitAssembler {
    /// https://tc39.es/ecma262/#sec-string.prototype.split
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
        loc: SourceLocation,
    ) -> TNode<NativeContext> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::parameter::<NativeContext>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-string.prototype.split
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl StringSubstringAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: StringSubstringDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: StringSubstringDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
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
        &self,
        mut from: TNode<RawPtrT>,
        mut tagged_source: TNode<String>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) -> TNode<String> {
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            one_byte_sequential =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            two_byte_sequential =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(self.base_code_assembler.p())
        );
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let tagged_source = tagged_source.p();
        let bail_if_source_transitioned = move || {
            self.goto_if_not(
                TNode::from_t_node(
                    self.is_external_string_map(self.load_map(TNode::from_t_node_string(*tagged_source))),
                ),
                if_bailout,
                GotoHint::None,
            );
        };
        self.branch_integral_t(
            TNode::from_t_node(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            BranchHint::None,
        );
        // The subject string is a sequential one-byte string.
        self.bind(one_byte_sequential);
        let result = TNode::<String>::from_t_node_seq_one_byte_string(
            self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqOneByteString(
                self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(character_count))),
            ),
        );
        bail_if_source_transitioned();
        self.copy_string_characters(
            from,
            result,
            from_index,
            self.int_ptr_constant(0),
            character_count,
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::ONE_BYTE_ENCODING,
        );
        var_result.assign(result);
        self.goto(end);
        // The subject string is a sequential two-byte string.
        self.bind(two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = self.element_offset_from_index::<IntPtrT>(
                from_index,
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            let end_offset = self.int_ptr_add(
                start_offset,
                self.element_offset_from_index::<IntPtrT>(character_count, ElementsKind::UINT16_ELEMENTS, 0),
            );
            let eight_char_loop_end = self.int_ptr_sub(
                end_offset,
                self.element_offset_from_index::<IntPtrT>(self.int_ptr_constant(8), ElementsKind::UINT16_ELEMENTS, 0),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(start_offset, self.base_code_assembler.p())
            );
            let raw_from = from;
            rt::object!(
                first_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_cursor.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                second_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_cursor.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                twobyte =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(start_offset),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            self.bind(first_loop);
            let chunk = self.raw_ptr_add(raw_from, var_cursor.value());
            let c1 = TNode::<Uint32T>::from_t_node_uint16_t(
                self.load::<Uint16T, MachineTypeOf<Uint16T>>(chunk.to_node_ptr()),
            );
            let c2 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)),
            ));
            let mut bits = self.word32_or_uint32_t(c1, c2);
            let c3 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(4)),
            ));
            bits = self.word32_or_uint32_t(bits, c3);
            let c4 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(6)),
            ));
            bits = self.word32_or_uint32_t(bits, c4);
            let c5 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(8)),
            ));
            bits = self.word32_or_uint32_t(bits, c5);
            let c6 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(10)),
            ));
            bits = self.word32_or_uint32_t(bits, c6);
            let c7 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(12)),
            ));
            bits = self.word32_or_uint32_t(bits, c7);
            let c8 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(14)),
            ));
            bits = self.word32_or_uint32_t(bits, c8);
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(bits),
                    TNode::from_t_node_uint32_t(self.uint32_constant(0xFF)),
                )),
                twobyte,
                GotoHint::None,
            );
            self.increment::<IntPtrT>(var_cursor, (8 * size_of::<u16>()) as i32);
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(var_cursor.value()),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            self.bind(second_loop);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_bits = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(self.uint32_constant(0), self.base_code_assembler.p())
            );
            let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_bits.cast()]), self.zone());
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                one_char_loop = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    AllocAndCopyStringCharactersClosure<RawPtrT>,
                >(AllocAndCopyStringCharactersClosure::<RawPtrT> {
                    from: from.p(),
                    this_: self.p(),
                    var_bits,
                    _of: PhantomData
                })
            );
            self.build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable::<IntPtrT>(
                vars.p(),
                var_cursor,
                var_cursor.value(),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(var_bits.value()),
                    TNode::from_t_node_uint32_t(self.uint32_constant(0xFF)),
                )),
                twobyte,
                GotoHint::None,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode::<String>::from_t_node_seq_one_byte_string(
                self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqOneByteString(
                    self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(character_count))),
                ),
            );
            bail_if_source_transitioned();
            self.copy_string_characters(
                from,
                result,
                from_index,
                self.int_ptr_constant(0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            var_result.assign(result);
            self.goto(end);
            self.bind(twobyte);
            let result = TNode::<String>::from_t_node_seq_two_byte_string(
                self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqTwoByteString(
                    self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(character_count))),
                ),
            );
            bail_if_source_transitioned();
            self.copy_string_characters(
                from,
                result,
                from_index,
                self.int_ptr_constant(0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            var_result.assign(result);
            self.goto(end);
        }
        self.bind(end);
        var_result.value()
    }

    pub unsafe fn alloc_and_copy_string_characters_string(
        &self,
        mut from: TNode<String>,
        mut tagged_source: TNode<String>,
        from_is_one_byte: TNode<BoolT>,
        from_index: TNode<IntPtrT>,
        character_count: TNode<IntPtrT>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) -> TNode<String> {
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            one_byte_sequential =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            two_byte_sequential =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(self.base_code_assembler.p())
        );
        // Allocations may trigger a GC that internalizes {tagged_source}, which
        // can forward-to-ThinString or free the external resource. Re-check and
        // bail to the runtime if the source transitioned.
        let tagged_source = tagged_source.p();
        let bail_if_source_transitioned = move || {
            self.goto_if_not(
                TNode::from_t_node(self.is_sequential_string(TNode::from_t_node_string(*tagged_source))),
                if_bailout,
                GotoHint::None,
            );
        };
        self.branch_integral_t(
            TNode::from_t_node(from_is_one_byte),
            one_byte_sequential,
            two_byte_sequential,
            BranchHint::None,
        );
        // The subject string is a sequential one-byte string.
        self.bind(one_byte_sequential);
        {
            rt::object!(
                by_characters =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                one_word =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let length = self.truncate_int_ptr_to_int32(character_count);
            if !FlagValues::STRING_SLICES.to_value() {
                self.goto_if(
                    TNode::from_t_node(self.int32_greater_than(
                        TNode::from_t_node_int32_t(length),
                        TNode::from_t_node_int32_t(self.int32_constant(MAX_SHORT_STRING_LENGTH)),
                    )),
                    by_characters,
                    GotoHint::None,
                );
            }
            let end_index = self.int_ptr_add(from_index, character_count);
            let unused_bits = {
                let length = length.p();
                move |bytes: i32| {
                    self.int32_sub(
                        self.int32_constant(bytes.wrapping_mul(BITS_PER_BYTE)),
                        self.word32_shl(*length, self.int32_constant(BITS_PER_BYTE_LOG2)),
                    )
                }
            };
            self.goto_if_not(
                TNode::from_t_node(self.int32_greater_than(
                    TNode::from_t_node_int32_t(length),
                    TNode::from_t_node_int32_t(self.int32_constant(INT64_SIZE)),
                )),
                one_word,
                GotoHint::None,
            );
            let first_characters = self.load_with_offset::<UintPtrT, MachineTypeOf<UintPtrT>>(
                from.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_add(from_index, self.int_ptr_constant((CHARACTERS_OFFSET - HEAP_OBJECT_TAG) as isize)),
                ),
            );
            var_result.assign(self.allocate_short_one_byte_string(
                self.unsigned(TNode::from_t_node_int32_t(length)),
                first_characters,
                self.load_short_string_characters(from, end_index, unused_bits(2 * INT64_SIZE)),
                by_characters,
            ));
            self.goto(end);
            self.bind(one_word);
            var_result.assign(self.allocate_short_one_byte_string(
                self.unsigned(TNode::from_t_node_int32_t(length)),
                self.load_short_string_characters(from, end_index, unused_bits(INT64_SIZE)),
                self.uint_ptr_constant(0),
                by_characters,
            ));
            self.goto(end);
            self.bind(by_characters);
        }
        let result = TNode::<String>::from_t_node_seq_one_byte_string(
            self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqOneByteString(
                self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(character_count))),
            ),
        );
        bail_if_source_transitioned();
        self.copy_string_characters(
            from,
            result,
            from_index,
            self.int_ptr_constant(0),
            character_count,
            StringEncoding::ONE_BYTE_ENCODING,
            StringEncoding::ONE_BYTE_ENCODING,
        );
        var_result.assign(result);
        self.goto(end);
        // The subject string is a sequential two-byte string.
        self.bind(two_byte_sequential);
        {
            // Check if the to-be-copied range happens to contain only one-byte
            // characters, and copy it to a one-byte string if so.
            // If the range is long enough, we check 8 characters at a time, to reduce
            // the amount of branching.
            // For a more readable version of this logic, see {StringFromTwoByteSlice}
            // in wasm.tq.
            let start_offset = self.element_offset_from_index::<IntPtrT>(
                from_index,
                ElementsKind::UINT16_ELEMENTS,
                SeqTwoByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
            );
            let end_offset = self.int_ptr_add(
                start_offset,
                self.element_offset_from_index::<IntPtrT>(character_count, ElementsKind::UINT16_ELEMENTS, 0),
            );
            let eight_char_loop_end = self.int_ptr_sub(
                end_offset,
                self.element_offset_from_index::<IntPtrT>(self.int_ptr_constant(8), ElementsKind::UINT16_ELEMENTS, 0),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(start_offset, self.base_code_assembler.p())
            );
            let raw_from = self.reinterpret_cast::<RawPtrT>(
                self.bitcast_tagged_to_word(TNode::from_t_node_string(from)).to_node_ptr(),
            );
            rt::object!(
                first_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_cursor.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                second_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_cursor.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                twobyte =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(start_offset),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            self.bind(first_loop);
            let chunk = self.raw_ptr_add(raw_from, var_cursor.value());
            let c1 = TNode::<Uint32T>::from_t_node_uint16_t(
                self.load::<Uint16T, MachineTypeOf<Uint16T>>(chunk.to_node_ptr()),
            );
            let c2 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)),
            ));
            let mut bits = self.word32_or_uint32_t(c1, c2);
            let c3 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(4)),
            ));
            bits = self.word32_or_uint32_t(bits, c3);
            let c4 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(6)),
            ));
            bits = self.word32_or_uint32_t(bits, c4);
            let c5 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(8)),
            ));
            bits = self.word32_or_uint32_t(bits, c5);
            let c6 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(10)),
            ));
            bits = self.word32_or_uint32_t(bits, c6);
            let c7 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(12)),
            ));
            bits = self.word32_or_uint32_t(bits, c7);
            let c8 = TNode::<Uint32T>::from_t_node_uint16_t(self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                chunk.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(14)),
            ));
            bits = self.word32_or_uint32_t(bits, c8);
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(bits),
                    TNode::from_t_node_uint32_t(self.uint32_constant(0xFF)),
                )),
                twobyte,
                GotoHint::None,
            );
            self.increment::<IntPtrT>(var_cursor, (8 * size_of::<u16>()) as i32);
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(var_cursor.value()),
                    TNode::from_t_node_int_ptr_t(eight_char_loop_end),
                )),
                first_loop,
                second_loop,
                BranchHint::None,
            );
            self.bind(second_loop);
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_bits = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(self.uint32_constant(0), self.base_code_assembler.p())
            );
            let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_bits.cast()]), self.zone());
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                one_char_loop = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    AllocAndCopyStringCharactersClosure<String>,
                >(AllocAndCopyStringCharactersClosure::<String> {
                    from: from.p(),
                    this_: self.p(),
                    var_bits,
                    _of: PhantomData
                })
            );
            self.build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable::<IntPtrT>(
                vars.p(),
                var_cursor,
                var_cursor.value(),
                end_offset,
                one_char_loop,
                size_of::<u16>() as i32,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(var_bits.value()),
                    TNode::from_t_node_uint32_t(self.uint32_constant(0xFF)),
                )),
                twobyte,
                GotoHint::None,
            );
            // Fallthrough: only one-byte characters in the to-be-copied range.
            let result = TNode::<String>::from_t_node_seq_one_byte_string(
                self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqOneByteString(
                    self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(character_count))),
                ),
            );
            bail_if_source_transitioned();
            self.copy_string_characters(
                from,
                result,
                from_index,
                self.int_ptr_constant(0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::ONE_BYTE_ENCODING,
            );
            var_result.assign(result);
            self.goto(end);
            self.bind(twobyte);
            let result = TNode::<String>::from_t_node_seq_two_byte_string(
                self.base_torque_generated_exported_macros_assembler.AllocateNonEmptySeqTwoByteString(
                    self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(character_count))),
                ),
            );
            bail_if_source_transitioned();
            self.copy_string_characters(
                from,
                result,
                from_index,
                self.int_ptr_constant(0),
                character_count,
                StringEncoding::TWO_BYTE_ENCODING,
                StringEncoding::TWO_BYTE_ENCODING,
            );
            var_result.assign(result);
            self.goto(end);
        }
        self.bind(end);
        var_result.value()
    }
}
