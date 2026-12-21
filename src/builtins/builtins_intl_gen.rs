// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::lib::string_view::string_view;
use crate::lib::utility::make_pair;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1401_VALUE, SOURCE_LOCATION_IMPL_1625_VALUE, SOURCE_LOCATION_IMPL_1754_VALUE,
    SOURCE_LOCATION_IMPL_1855_VALUE, SOURCE_LOCATION_IMPL_1866_VALUE, SOURCE_LOCATION_IMPL_194_VALUE,
    SOURCE_LOCATION_IMPL_642_VALUE, SOURCE_LOCATION_IMPL_650_VALUE, SOURCE_LOCATION_IMPL_696_VALUE,
    SOURCE_LOCATION_IMPL_94_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, IndexAdvanceMode, ToDirectStringAssembler,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_67, ArrayIncludesHoleyDoublesDescriptorParameterIndices_68,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MachineTypeOf, PHI_MACHINE_REPRESENTATION_OF, TNode, Uint16T, Uint8T, Word32T,
};
use crate::src::common::globals::{CHAR_SIZE, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::intl_objects::CASE_MAPPING_SPECIAL_LOCALES;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IntlBuiltinsAssembler, base: CodeStubAssembler);

impl IntlBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToLowerCaseKind {
    ToLowerCase,
    ToLocaleLowerCase,
}

impl IntlBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn pointer_to_seq_string_data(&self, seq_string: TNode<String>) -> TNode<IntPtrT> {
        const {
            assert!(
                offset_of!(SeqOneByteString, flexible_array_member_data) as i32
                    == offset_of!(SeqTwoByteString, flexible_array_member_data) as i32
            )
        };
        self.int_ptr_add(
            self.bitcast_tagged_to_word(TNode::from_t_node_string(seq_string)),
            self.int_ptr_constant(SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize),
        )
    }

    #[inline]
    pub unsafe fn get_char(&self, seq_string: TNode<SeqOneByteString>, index: i32) -> TNode<Uint8T> {
        let effective_offset = (SeqOneByteString::offset_of_data_start() as usize)
            .wrapping_add(size_of::<u8>() * index as usize)
            .wrapping_sub(HEAP_OBJECT_TAG as usize);
        self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
            seq_string.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(effective_offset as isize)),
        )
    }

    /// Jumps to {target} if the first two characters of {seq_string} equal
    /// {pattern} ignoring case.
    #[inline]
    pub unsafe fn jump_if_starts_with_ignore_case(
        &self,
        seq_string: TNode<SeqOneByteString>,
        pattern: string_view,
        target: Ptr<CodeAssemblerLabel>,
    ) {
        let effective_offset = SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as usize;
        let raw = self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
            seq_string.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(effective_offset as isize)),
        );
        // DCHECK_EQ(pattern.length(), 2);
        let raw_pattern = (*pattern.index(0) as i32).wrapping_add((*pattern.index(1) as i32) << 8);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(
                    self.word32_or(TNode::from_t_node_uint16_t(raw), self.int32_constant(0x2020)),
                ),
                TNode::from_t_node_int32_t(self.int32_constant(raw_pattern)),
            )),
            target,
            GotoHint::None,
        );
    }

    #[inline]
    pub unsafe fn is_non_alpha(&self, character: TNode<Uint8T>) -> TNode<BoolT> {
        self.uint32_greater_than(
            TNode::from_t_node_int32_t(self.int32_sub(
                self.word32_or(TNode::from_t_node_uint8_t(character), self.int32_constant(0x20)),
                self.int32_constant(b'a' as i32),
            )),
            TNode::from_t_node_int32_t(self.int32_constant(b'z' as i32 - b'a' as i32)),
        )
    }
}

impl Generate {
    pub unsafe fn StringToLowerCaseIntl(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StringToLowerCaseIntlAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringToLowerCaseIntl".p(),
            c"../../src/builtins/builtins-intl-gen.cc".p(),
            83,
        );
        assembler.emit_builtin_prolog(builtin::StringToLowerCaseIntl);
        assembler.generate_string_to_lower_case_intl_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

rt::derives!(StringToLowerCaseIntlAssembler, base: IntlBuiltinsAssembler);

impl StringToLowerCaseIntlAssembler {
    pub unsafe fn generate_string_to_lower_case_intl_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_67::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1401_VALUE.p() }),
        );
        let string = self.parameter::<String>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_67::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_696_VALUE.p() }),
        );
        // maybe_locales
        let a = TNode::<Object>::new();
        rt::object!(
            function<*const __policy_storage, *mut TNode<JSAny>>,
            t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                GenerateStringToLowerCaseIntlImplClosure,
            >(GenerateStringToLowerCaseIntlImplClosure { this_: self.p() })
        );
        self.to_lower_case_impl(string, a, context, ToLowerCaseKind::ToLowerCase, t);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IntlBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStringToLowerCaseIntlImplClosure {
    pub this_: Ptr<StringToLowerCaseIntlAssembler>,
}

impl GenerateStringToLowerCaseIntlImplClosure {
    #[inline]
    pub unsafe fn call(&self, ret_: TNode<Object>) { self.this_.return_(ret_); }
}

impl StringToLowerCaseIntlAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_67,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { IntlBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for StringToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToLowerCaseIntlAssembler) { StringToLowerCaseIntlAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn WasmStringToLowerCaseIntl(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmStringToLowerCaseIntlAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmStringToLowerCaseIntl".p(),
            c"../../src/builtins/builtins-intl-gen.cc".p(),
            92,
        );
        assembler.emit_builtin_prolog(builtin::WasmStringToLowerCaseIntl);
        assembler.generate_wasm_string_to_lower_case_intl_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

rt::derives!(WasmStringToLowerCaseIntlAssembler, base: IntlBuiltinsAssembler);

impl WasmStringToLowerCaseIntlAssembler {
    pub unsafe fn generate_wasm_string_to_lower_case_intl_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_68::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_650_VALUE.p() }),
        );
        let string = self.parameter::<String>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_68::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1754_VALUE.p() }),
        );
        // maybe_locales
        let a = TNode::<Object>::new();
        rt::object!(
            function<*const __policy_storage, *mut TNode<JSAny>>,
            t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                GenerateWasmStringToLowerCaseIntlImplClosure,
            >(GenerateWasmStringToLowerCaseIntlImplClosure { this_: self.p() })
        );
        self.to_lower_case_impl(string, a, context, ToLowerCaseKind::ToLowerCase, t);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IntlBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWasmStringToLowerCaseIntlImplClosure {
    pub this_: Ptr<WasmStringToLowerCaseIntlAssembler>,
}

impl GenerateWasmStringToLowerCaseIntlImplClosure {
    #[inline]
    pub unsafe fn call(&self, ret_: TNode<Object>) { self.this_.return_(ret_); }
}

impl WasmStringToLowerCaseIntlAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_68,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { IntlBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for WasmStringToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringToLowerCaseIntlAssembler) {
        WasmStringToLowerCaseIntlAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.tolowercase
    pub unsafe fn StringPrototypeToLowerCaseIntl(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        rt::object!(assembler = StringPrototypeToLowerCaseIntlAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringPrototypeToLowerCaseIntl".p(),
            c"../../src/builtins/builtins-intl-gen.cc".p(),
            106,
        );
        assembler.emit_builtin_prolog(builtin::StringPrototypeToLowerCaseIntl);
        assembler.generate_string_prototype_to_lower_case_intl_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

rt::derives!(StringPrototypeToLowerCaseIntlAssembler, base: IntlBuiltinsAssembler);

impl StringPrototypeToLowerCaseIntlAssembler {
    pub unsafe fn generate_string_prototype_to_lower_case_intl_impl(&self) {
        let maybe_string = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_194_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1625_VALUE.p() }),
        );
        let string = self.to_this_string(context, maybe_string, c"String.prototype.toLowerCase".p());
        self.return_(self.call_builtin_with_arg::<Object, String>(
            builtin::StringToLowerCaseIntl,
            TNode::from_t_node_context(context),
            string,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IntlBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IntlBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
    }
}

impl rt::Destroy for StringPrototypeToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeToLowerCaseIntlAssembler) {
        StringPrototypeToLowerCaseIntlAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    pub unsafe fn StringPrototypeToLocaleLowerCase(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        rt::object!(assembler = StringPrototypeToLocaleLowerCaseAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringPrototypeToLocaleLowerCase".p(),
            c"../../src/builtins/builtins-intl-gen.cc".p(),
            117,
        );
        assembler.emit_builtin_prolog(builtin::StringPrototypeToLocaleLowerCase);
        assembler.generate_string_prototype_to_locale_lower_case_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLocaleLowerCaseAssembler {
    pub base: IntlBuiltinsAssembler,
}

rt::derives!(StringPrototypeToLocaleLowerCaseAssembler, base: IntlBuiltinsAssembler);

impl StringPrototypeToLocaleLowerCaseAssembler {
    pub unsafe fn generate_string_prototype_to_locale_lower_case_impl(&self) {
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119::JSActualArgumentsCount);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let maybe_string = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_642_VALUE.p() }),
        );
        let maybe_locales = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(0));
        let string = self.to_this_string(context, maybe_string, c"String.prototype.toLocaleLowerCase".p());
        self.to_lower_case_impl(
            string,
            maybe_locales,
            context,
            ToLowerCaseKind::ToLocaleLowerCase,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<JSAny>>>(rt::function!(
                    move |ret_: *mut TNode<JSAny>| {
                        let ret_ = *ret_;
                        args.pop_and_return(ret_);
                    }
                ))
                .0,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IntlBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IntlBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for StringPrototypeToLocaleLowerCaseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeToLocaleLowerCaseAssembler) {
        StringPrototypeToLocaleLowerCaseAssembler::destroy(&*this)
    }
}

impl IntlBuiltinsAssembler {
    /// This needs a Context because it can throw, because there is one case where
    /// it can grow the string's length: "\u0130".toLowerCase().length == 2.
    pub unsafe fn to_lower_case_impl(
        &self,
        string: TNode<String>,
        maybe_locales: TNode<Object>,
        context: TNode<Context>,
        kind: ToLowerCaseKind,
        return_fct: Ptr<function<*const __policy_storage, *mut TNode<JSAny>>>,
    ) {
        rt::object!(
            call_c = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Unpack strings if possible, and bail to runtime unless we get a one-byte
        // flat string.
        rt::object!(
            to_direct = ToDirectStringAssembler::construct(
                self.state(),
                string,
                Flags::from_flag(ToDirectStringAssembler::DONT_UNPACK_SLICED_STRINGS)
            )
        );
        to_direct.try_to_direct(runtime);
        if matches!(kind, ToLowerCaseKind::ToLocaleLowerCase) {
            rt::object!(
                fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_locale =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_undefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // Check for fast locales.
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    maybe_locales,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1855_VALUE.p() }),
                )),
                is_undefined,
                GotoHint::None,
            );
            // Passing a Smi as locales requires performing a ToObject conversion
            // followed by reading the length property and the "indexed" properties of
            // it until a valid locale is found.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_locales))),
                runtime,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_string(cast!(self, maybe_locales, Object, HeapObject))),
                runtime,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_seq_one_byte_string(cast!(self, maybe_locales, Object, HeapObject))),
                runtime,
                GotoHint::None,
            );
            let locale = cast!(self, maybe_locales, Object, SeqOneByteString);
            let locale_length =
                self.load_string_length_as_word32(TNode::<String>::from_t_node_seq_one_byte_string(locale));
            self.goto_if(
                TNode::from_t_node(self.int32_less_than(
                    TNode::from_t_node_uint32_t(locale_length),
                    TNode::from_t_node_int32_t(self.int32_constant(2)),
                )),
                runtime,
                GotoHint::None,
            );
            self.goto_if(TNode::from_t_node(self.is_non_alpha(self.get_char(locale, 0))), runtime, GotoHint::None);
            self.goto_if(TNode::from_t_node(self.is_non_alpha(self.get_char(locale, 1))), runtime, GotoHint::None);
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(locale_length),
                    TNode::from_t_node_int32_t(self.int32_constant(2)),
                )),
                check_locale,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_not_equal(
                    TNode::from_t_node_uint32_t(locale_length),
                    TNode::from_t_node_int32_t(self.int32_constant(5)),
                )),
                runtime,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_not_equal(
                    TNode::from_t_node_uint8_t(self.get_char(locale, 2)),
                    TNode::from_t_node_int32_t(self.int32_constant(b'-' as i32)),
                )),
                runtime,
                GotoHint::None,
            );
            self.goto_if(TNode::from_t_node(self.is_non_alpha(self.get_char(locale, 3))), runtime, GotoHint::None);
            self.goto_if(TNode::from_t_node(self.is_non_alpha(self.get_char(locale, 4))), runtime, GotoHint::None);
            self.goto(check_locale);
            self.bind(is_undefined);
            self.goto_if(
                TNode::from_t_node(self.word32_not_equal(
                    TNode::from_t_node_uint8_t(self.load::<Uint8T, MachineTypeOf<Uint8T>>(
                        self.isolate_field(IsolateFieldId::DefaultLocaleMayRequireSpecialCaseMapping).to_node_ptr(),
                    )),
                    TNode::from_t_node_int32_t(self.int32_constant(0)),
                )),
                runtime,
                GotoHint::None,
            );
            self.goto(fast);
            self.bind(check_locale);
            for special_locale in rt::values_in(CASE_MAPPING_SPECIAL_LOCALES.p()) {
                self.jump_if_starts_with_ignore_case(locale, special_locale, runtime);
            }
            self.goto(fast);
            self.bind(fast);
        }
        // Early exit on empty string.
        let length = self.load_string_length_as_word32(string);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_uint32_t(self.uint32_constant(0)),
            )),
            return_string,
            GotoHint::None,
        );
        let is_one_byte = to_direct.is_one_byte();
        self.goto_if_not(TNode::from_t_node(is_one_byte), runtime, GotoHint::None);
        // For short strings, do the conversion in CSA through the lookup table.

        let dst = TNode::<String>::from_t_node_seq_one_byte_string_union(
            self.base_torque_generated_exported_macros_assembler.AllocateSeqOneByteString(length),
        );
        let max_short_string_length: i32 = 24; // Determined empirically.
        self.goto_if(
            TNode::from_t_node(self.uint32_greater_than(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_uint32_t(self.uint32_constant(max_short_string_length as u32)),
            )),
            call_c,
            GotoHint::None,
        );
        {
            // The allocation above may have internalized a shared source, forwarding
            // it to a ThinString or freeing an external resource. The loop below would
            // read that through a stale raw pointer, so bail out instead. {call_c}
            // re-resolves the source and needs no such check.
            to_direct.bail_if_transitioned(runtime);
            let dst_ptr = self.pointer_to_seq_string_data(dst);
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.int_ptr_constant(0), self.base_code_assembler.p())
            );
            let start_address = self.reinterpret_cast::<IntPtrT>(to_direct.pointer_to_data(call_c).to_node_ptr());
            let end_address = self.signed_word_t(self.int_ptr_add_word_t(
                TNode::from_t_node_int_ptr_t(start_address),
                TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_uint32_t(length))),
            ));
            let to_lower_table_addr = self.external_constant(ExternalReference::intl_to_latin1_lower_table());
            rt::object!(
                TypedCodeAssemblerVariable<Word32T>,
                var_did_change = TypedCodeAssemblerVariable::<Word32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(0)),
                    self.base_code_assembler.p()
                )
            );
            let push_vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[var_cursor.cast(), var_did_change.cast()]),
                self.zone(),
            );
            self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(push_vars.p(), start_address, end_address, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(move |current: *mut TNode<IntPtrT>| {
                let current = *current;
                let c = self.load::<Uint8T, MachineTypeOf<Uint8T>>(current.to_node_ptr());
                let lower = self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(to_lower_table_addr.to_node_ptr(), TNode::from_t_node_int_ptr_t(self.change_int32_to_int_ptr(TNode::from_t_node_uint8_t(c))));
                self.store_no_write_barrier_with_value(MachineRepresentation::Word8, dst_ptr.to_node_ptr(), var_cursor.value().to_node_ptr(), lower.to_node_ptr());
                var_did_change.assign(self.word32_or_word32_t(TNode::from_t_node(self.word32_not_equal(TNode::from_t_node_uint8_t(c), TNode::from_t_node_uint8_t(lower))), var_did_change.value()));
                self.increment::<IntPtrT>(var_cursor, 1);
            })).0), CHAR_SIZE, CodeStubAssembler::NO_LOOP_UNROLLING, IndexAdvanceMode::Post);
            // Return the original string if it remained unchanged in order to preserve
            // e.g. internalization and private symbols (such as the preserved object
            // hash) on the source string.
            self.goto_if_not(
                TNode::<IntegralT>::from_t_node_word32_t(var_did_change.value()),
                return_string,
                GotoHint::None,
            );
            return_fct.call_2(TNode::<JSAny>::from_t_node_string(dst));
        }
        // Call into C for case conversion. The signature is:
        // String convert_one_byte_to_lower(String src, String dst);
        self.bind(call_c);
        let src = to_direct.string();
        let function_addr = self.external_constant(ExternalReference::intl_convert_one_byte_to_lower());
        let type_tagged = MachineType::AnyTagged();
        let result = cast!(
            self,
            self.call_c_function_with_2_cargs::<String, String>(
                function_addr.to_node_ptr(),
                optional_3::from_value_2(type_tagged),
                make_pair::<Ptr<MachineType>, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(type_tagged, src),
                make_pair::<Ptr<MachineType>, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(type_tagged, dst)
            ),
            String
        );
        return_fct.call_2(TNode::<JSAny>::from_t_node_string(result));
        self.bind(return_string);
        return_fct.call_2(TNode::<JSAny>::from_t_node_string(string));
        self.bind(runtime);
        if matches!(kind, ToLowerCaseKind::ToLocaleLowerCase) {
            return_fct.call_2(self.call_runtime_object_t_node::<JSAny, String>(
                FunctionId::StringToLocaleLowerCase,
                TNode::from_t_node_context(context),
                string,
                maybe_locales,
            ));
        } else {
            rt::dcheck!(matches!(kind, ToLowerCaseKind::ToLowerCase));
            return_fct.call_2(self.call_runtime_with_arg_2::<JSAny, String>(
                FunctionId::StringToLowerCaseIntl,
                TNode::from_t_node_context(context),
                string,
            ));
        }
    }

    pub unsafe fn list_format_common(
        &self,
        context: TNode<Context>,
        argc: TNode<Int32T>,
        format_func_id: FunctionId,
        method_name: Ptr<i8>,
    ) {
        rt::local!(args = CodeStubArguments::construct_int32_t(self.p().cast(), argc));
        // Label has_list(this);
        // 1. Let lf be this value.
        // 2. If Type(lf) is not Object, throw a TypeError exception.
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        // 3. If lf does not have an [[InitializedListFormat]] internal slot, throw a
        // type_error exception.
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_LIST_FORMAT_TYPE, method_name);
        let list_format = cast!(self, receiver, Object, JSListFormat);
        let list = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(0));
        // 4. Let stringList be ? StringListFromIterable(list).
        let string_list = self.call_builtin_with_arg::<Object, Object>(
            builtin::StringListFromIterable,
            TNode::from_t_node_context(context),
            list,
        );
        // 6. Return ? FormatList(lf, stringList).
        args.pop_and_return(self.call_runtime_object_t_node::<JSAny, JSListFormat>(
            format_func_id,
            TNode::from_t_node_context(context),
            list_format,
            string_list,
        ));
    }
}

impl Generate {
    /// https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
    pub unsafe fn ListFormatPrototypeFormat(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        rt::object!(assembler = ListFormatPrototypeFormatAssembler::construct(state));
        state.set_initial_debug_information(
            c"ListFormatPrototypeFormat".p(),
            c"../../src/builtins/builtins-intl-gen.cc".p(),
            304,
        );
        assembler.emit_builtin_prolog(builtin::ListFormatPrototypeFormat);
        assembler.generate_list_format_prototype_format_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatPrototypeFormatAssembler {
    pub base: IntlBuiltinsAssembler,
}

rt::derives!(ListFormatPrototypeFormatAssembler, base: IntlBuiltinsAssembler);

impl ListFormatPrototypeFormatAssembler {
    pub unsafe fn generate_list_format_prototype_format_impl(&self) {
        self.list_format_common(
            self.parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102::Context,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1866_VALUE.p() }),
            ),
            self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102::JSActualArgumentsCount,
            ),
            FunctionId::FormatList,
            c"Intl.ListFormat.prototype.format".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IntlBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IntlBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ListFormatPrototypeFormatAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListFormatPrototypeFormatAssembler) {
        ListFormatPrototypeFormatAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
    pub unsafe fn ListFormatPrototypeFormatToParts(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        rt::object!(assembler = ListFormatPrototypeFormatToPartsAssembler::construct(state));
        state.set_initial_debug_information(
            c"ListFormatPrototypeFormatToParts".p(),
            c"../../src/builtins/builtins-intl-gen.cc".p(),
            312,
        );
        assembler.emit_builtin_prolog(builtin::ListFormatPrototypeFormatToParts);
        assembler.generate_list_format_prototype_format_to_parts_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatPrototypeFormatToPartsAssembler {
    pub base: IntlBuiltinsAssembler,
}

rt::derives!(ListFormatPrototypeFormatToPartsAssembler, base: IntlBuiltinsAssembler);

impl ListFormatPrototypeFormatToPartsAssembler {
    pub unsafe fn generate_list_format_prototype_format_to_parts_impl(&self) {
        self.list_format_common(
            self.parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101::Context,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() }),
            ),
            self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101::JSActualArgumentsCount,
            ),
            FunctionId::FormatListToParts,
            c"Intl.ListFormat.prototype.formatToParts".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IntlBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IntlBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ListFormatPrototypeFormatToPartsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListFormatPrototypeFormatToPartsAssembler) {
        ListFormatPrototypeFormatToPartsAssembler::destroy(&*this)
    }
}
