// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{CallWithArgs, CallWithRet};
use crate::lib::utility::make_pair;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1003_VALUE, SOURCE_LOCATION_IMPL_1040_VALUE, SOURCE_LOCATION_IMPL_1362_VALUE,
    SOURCE_LOCATION_IMPL_1642_VALUE, SOURCE_LOCATION_IMPL_1746_VALUE, SOURCE_LOCATION_IMPL_214_VALUE,
    SOURCE_LOCATION_IMPL_348_VALUE, SOURCE_LOCATION_IMPL_426_VALUE, SOURCE_LOCATION_IMPL_438_VALUE,
    SOURCE_LOCATION_IMPL_616_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, IndexAdvanceMode, ToDirectStringAssembler,
};
use crate::src::codegen::define_code_stub_assembler_macros::bind;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_64, ArrayIncludesHoleyDoublesDescriptorParameterIndices_65,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF, TNode, Uint8T, Word32T, WordT,
};
use crate::src::common::globals::{CHAR_SIZE, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, TypedCodeAssemblerVariable, cast_2,
};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::CASE_MAPPING_SPECIAL_LOCALES;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::union::{JSAny, MaybeObject};
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl IntlBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToLowerCaseKind {
    ToLowerCase,
    ToLocaleLowerCase,
}

impl IntlBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn pointer_to_seq_string_data(this: *mut Self, seq_string: TNode<String>) -> TNode<IntPtrT> {
        const {
            assert!(
                offset_of!(SeqOneByteString, flexible_array_member_data) as i32
                    == offset_of!(SeqTwoByteString, flexible_array_member_data) as i32
            )
        };
        CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::bitcast_tagged_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_string(seq_string),
            ),
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        )
    }

    #[inline]
    pub unsafe fn get_char(this: *mut Self, seq_string: TNode<SeqOneByteString>, index: i32) -> TNode<Uint8T> {
        let effective_offset = (SeqOneByteString::offset_of_data_start() as usize)
            .wrapping_add(size_of::<u8>() * index as usize)
            .wrapping_sub(HEAP_OBJECT_TAG as usize);
        CodeAssembler::load_with_offset_uint8_t(
            &raw mut (*this).base.base_code_assembler,
            seq_string.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                effective_offset as isize,
            )),
        )
    }

    /// Jumps to {target} if the first two characters of {seq_string} equal
    /// {pattern} ignoring case.
    #[inline]
    pub unsafe fn jump_if_starts_with_ignore_case(
        this: *mut Self,
        seq_string: TNode<SeqOneByteString>,
        pattern: string_view,
        target: *mut CodeAssemblerLabel,
    ) {
        let effective_offset = SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as usize;
        let raw = CodeAssembler::load_with_offset_uint16_t(
            &raw mut (*this).base.base_code_assembler,
            seq_string.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                effective_offset as isize,
            )),
        );
        let raw_pattern = (*pattern.index(0) as i32).wrapping_add((*pattern.index(1) as i32) << 8);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_or(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Int32T>::from_t_node_uint16_t(raw),
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0x2020),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    raw_pattern,
                )),
            )),
            target,
            GotoHint::None,
        );
    }

    #[inline]
    pub unsafe fn is_non_alpha(this: *mut Self, character: TNode<Uint8T>) -> TNode<BoolT> {
        CodeAssembler::uint32_greater_than(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_sub(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word32_or(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Int32T>::from_t_node_uint8_t(character),
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0x20),
                ),
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'a' as i32),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                b'z' as i32 - b'a' as i32,
            )),
        )
    }
}

impl Generate {
    pub unsafe fn StringToLowerCaseIntl(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StringToLowerCaseIntlAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringToLowerCaseIntl".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            83,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringToLowerCaseIntl);
        StringToLowerCaseIntlAssembler::generate_string_to_lower_case_intl_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl StringToLowerCaseIntlAssembler {
    pub unsafe fn generate_string_to_lower_case_intl_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_64::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_426_VALUE.p() }),
        );
        let string = Self::parameter::<String>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_64::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1003_VALUE.p() }),
        );
        // maybe_locales
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<JSAny>>);
            IntlBuiltinsAssembler::to_lower_case_impl(
                this as *mut IntlBuiltinsAssembler,
                string,
                TNode::<Object>::new(),
                context,
                ToLowerCaseKind::ToLowerCase,
                {
                    function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                        GenerateStringToLowerCaseIntlImplClosure,
                    >(t.p(), GenerateStringToLowerCaseIntlImplClosure { this_: this });
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IntlBuiltinsAssembler::destroy(this as *mut IntlBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStringToLowerCaseIntlImplClosure {
    pub this_: *mut StringToLowerCaseIntlAssembler,
}

impl GenerateStringToLowerCaseIntlImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ret_: TNode<Object>) {
        CodeAssembler::return_(&raw mut (*(*this).this_).base.base.base_code_assembler, ret_);
    }
}

impl StringToLowerCaseIntlAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_64,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::construct(this as *mut IntlBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StringToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToLowerCaseIntlAssembler) { StringToLowerCaseIntlAssembler::destroy(this) }
}

rt::forward!(GenerateStringToLowerCaseIntlImplClosure as CallWithRet<TNode<Object>>: call(this: *const Self, ret_: TNode<Object>) = Self::call);

impl Generate {
    pub unsafe fn WasmStringToLowerCaseIntl(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmStringToLowerCaseIntlAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmStringToLowerCaseIntl".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            92,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmStringToLowerCaseIntl);
        WasmStringToLowerCaseIntlAssembler::generate_wasm_string_to_lower_case_intl_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl WasmStringToLowerCaseIntlAssembler {
    pub unsafe fn generate_wasm_string_to_lower_case_intl_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_65::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_214_VALUE.p() }),
        );
        let string = Self::parameter::<String>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_65::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_616_VALUE.p() }),
        );
        // maybe_locales
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<JSAny>>);
            IntlBuiltinsAssembler::to_lower_case_impl(
                this as *mut IntlBuiltinsAssembler,
                string,
                TNode::<Object>::new(),
                context,
                ToLowerCaseKind::ToLowerCase,
                {
                    function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                        GenerateWasmStringToLowerCaseIntlImplClosure,
                    >(t.p(), GenerateWasmStringToLowerCaseIntlImplClosure { this_: this });
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IntlBuiltinsAssembler::destroy(this as *mut IntlBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWasmStringToLowerCaseIntlImplClosure {
    pub this_: *mut WasmStringToLowerCaseIntlAssembler,
}

impl GenerateWasmStringToLowerCaseIntlImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ret_: TNode<Object>) {
        CodeAssembler::return_(&raw mut (*(*this).this_).base.base.base_code_assembler, ret_);
    }
}

impl WasmStringToLowerCaseIntlAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_65,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::construct(this as *mut IntlBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmStringToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringToLowerCaseIntlAssembler) {
        WasmStringToLowerCaseIntlAssembler::destroy(this)
    }
}

rt::forward!(GenerateWasmStringToLowerCaseIntlImplClosure as CallWithRet<TNode<Object>>: call(this: *const Self, ret_: TNode<Object>) = Self::call);

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.tolowercase
    pub unsafe fn StringPrototypeToLowerCaseIntl(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        rt::object!(assembler = StringPrototypeToLowerCaseIntlAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringPrototypeToLowerCaseIntl".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            106,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::StringPrototypeToLowerCaseIntl,
        );
        StringPrototypeToLowerCaseIntlAssembler::generate_string_prototype_to_lower_case_intl_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl StringPrototypeToLowerCaseIntlAssembler {
    pub unsafe fn generate_string_prototype_to_lower_case_intl_impl(this: *mut Self) {
        let maybe_string = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_348_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1040_VALUE.p() }),
        );
        let string = CodeStubAssembler::to_this_string(
            &raw mut (*this).base.base,
            context,
            maybe_string,
            c"String.prototype.toLowerCase".as_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin_object::<String>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::StringToLowerCaseIntl,
                TNode::<Object>::from_t_node_context(context),
                string,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IntlBuiltinsAssembler::destroy(this as *mut IntlBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::construct(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
    }
}

impl rt::Destroy for StringPrototypeToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeToLowerCaseIntlAssembler) {
        StringPrototypeToLowerCaseIntlAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    pub unsafe fn StringPrototypeToLocaleLowerCase(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        rt::object!(assembler = StringPrototypeToLocaleLowerCaseAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringPrototypeToLocaleLowerCase".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            117,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::StringPrototypeToLocaleLowerCase,
        );
        StringPrototypeToLocaleLowerCaseAssembler::generate_string_prototype_to_locale_lower_case_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLocaleLowerCaseAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl StringPrototypeToLocaleLowerCaseAssembler {
    pub unsafe fn generate_string_prototype_to_locale_lower_case_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119::JSActualArgumentsCount,
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let maybe_string = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1642_VALUE.p() }),
        );
        let maybe_locales =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 0));
        let string = CodeStubAssembler::to_this_string(
            &raw mut (*this).base.base,
            context,
            maybe_string,
            c"String.prototype.toLocaleLowerCase".as_ptr(),
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<JSAny>>);
            function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                GenerateStringPrototypeToLocaleLowerCaseImplClosure,
            >(t.p(), GenerateStringPrototypeToLocaleLowerCaseImplClosure { args });
            IntlBuiltinsAssembler::to_lower_case_impl(
                this as *mut IntlBuiltinsAssembler,
                string,
                maybe_locales,
                context,
                ToLowerCaseKind::ToLocaleLowerCase,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IntlBuiltinsAssembler::destroy(this as *mut IntlBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStringPrototypeToLocaleLowerCaseImplClosure {
    pub args: *mut CodeStubArguments,
}

impl GenerateStringPrototypeToLocaleLowerCaseImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ret_: TNode<JSAny>) { CodeStubArguments::pop_and_return((*this).args, ret_); }
}

impl StringPrototypeToLocaleLowerCaseAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::construct(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StringPrototypeToLocaleLowerCaseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeToLocaleLowerCaseAssembler) {
        StringPrototypeToLocaleLowerCaseAssembler::destroy(this)
    }
}

rt::forward!(GenerateStringPrototypeToLocaleLowerCaseImplClosure as CallWithArgs<TNode<JSAny>, ()>: call(this: *const Self, ret_: TNode<JSAny>) = Self::call);

impl IntlBuiltinsAssembler {
    /// This needs a Context because it can throw, because there is one case where
    /// it can grow the string's length: "\u0130".toLowerCase().length == 2.
    pub unsafe fn to_lower_case_impl(
        this: *mut Self,
        string: TNode<String>,
        maybe_locales: TNode<Object>,
        context: TNode<Context>,
        kind: ToLowerCaseKind,
        return_fct: *mut function<*const __policy_storage, *mut TNode<JSAny>>,
    ) {
        rt::object!(
            call_c = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_string = CodeAssemblerLabel::construct(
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
        // Unpack strings if possible, and bail to runtime unless we get a one-byte
        // flat string.
        rt::object!(
            to_direct = ToDirectStringAssembler::construct(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                string,
                Flags::<u32, u32, u32>::from_flag(ToDirectStringAssembler::DONT_UNPACK_SLICED_STRINGS)
            )
        );
        ToDirectStringAssembler::try_to_direct(to_direct, runtime);
        if matches!(kind, ToLowerCaseKind::ToLocaleLowerCase) {
            rt::object!(
                fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_locale = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Check for fast locales.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    maybe_locales,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1362_VALUE.p() }),
                )),
                is_undefined,
                GotoHint::None,
            );
            // Passing a Smi as locales requires performing a ToObject conversion
            // followed by reading the length property and the "indexed" properties of
            // it until a valid locale is found.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(maybe_locales),
                )),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                    this as *mut CodeStubAssembler,
                    cast_2!(this, maybe_locales),
                )),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_seq_one_byte_string(
                    this as *mut CodeStubAssembler,
                    cast_2!(this, maybe_locales),
                )),
                runtime,
                GotoHint::None,
            );
            let locale = <CodeAssemblerCheckedNode<Object, true>>::to_seq_one_byte_string_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    maybe_locales,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let locale_length = CodeStubAssembler::load_string_length_as_word32(
                this as *mut CodeStubAssembler,
                TNode::<String>::from_t_node_seq_one_byte_string(locale),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(locale_length),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        2,
                    )),
                )),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(Self::is_non_alpha(this, Self::get_char(this, locale, 0))),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(Self::is_non_alpha(this, Self::get_char(this, locale, 1))),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(locale_length),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        2,
                    )),
                )),
                check_locale,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(locale_length),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        5,
                    )),
                )),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint8_t(Self::get_char(this, locale, 2)),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        b'-' as i32,
                    )),
                )),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(Self::is_non_alpha(this, Self::get_char(this, locale, 3))),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(Self::is_non_alpha(this, Self::get_char(this, locale, 4))),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_locale);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, is_undefined);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint8_t(CodeAssembler::load_uint8_t(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::isolate_field(
                            &raw mut (*this).base.base_code_assembler,
                            IsolateFieldId::DefaultLocaleMayRequireSpecialCaseMapping,
                        )
                        .to_node_ptr(),
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                runtime,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, fast);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, check_locale);
            for special_locale in rt::values_in(CASE_MAPPING_SPECIAL_LOCALES.p()) {
                Self::jump_if_starts_with_ignore_case(this, locale, special_locale, runtime);
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, fast);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, fast);
        }
        // Early exit on empty string.
        let length = CodeStubAssembler::load_string_length_as_word32(this as *mut CodeStubAssembler, string);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            return_string,
            GotoHint::None,
        );
        let is_one_byte = ToDirectStringAssembler::is_one_byte(to_direct);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(is_one_byte),
            runtime,
            GotoHint::None,
        );
        // For short strings, do the conversion in CSA through the lookup table.

        let dst = TNode::<String>::from_t_node_seq_one_byte_string_union(
            TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                length,
            ),
        );
        let max_short_string_length: i32 = 24; // Determined empirically.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    max_short_string_length as u32,
                )),
            )),
            call_c,
            GotoHint::None,
        );
        {
            // The allocation above may have internalized a shared source, forwarding
            // it to a ThinString or freeing an external resource. The loop below would
            // read that through a stale raw pointer, so bail out instead. {call_c}
            // re-resolves the source and needs no such check.
            ToDirectStringAssembler::bail_if_transitioned(to_direct, runtime);
            let dst_ptr = Self::pointer_to_seq_string_data(this, dst);
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let start_address = CodeAssembler::reinterpret_cast::<IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                ToDirectStringAssembler::pointer_to_data(to_direct, call_c).to_node_ptr(),
            );
            let end_address = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::int_ptr_add_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(start_address),
                    TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(length),
                    )),
                ),
            );
            let to_lower_table_addr = CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::intl_to_latin1_lower_table(),
            );
            rt::object!(
                TypedCodeAssemblerVariable<Word32T>,
                var_did_change = TypedCodeAssemblerVariable::<Word32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0
                    )),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let push_vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[
                    var_cursor as *mut CodeAssemblerVariable,
                    var_did_change as *mut CodeAssemblerVariable,
                ]),
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            {
                rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
                function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<ToLowerCaseImplClosure>(
                    t.p(),
                    ToLowerCaseImplClosure {
                        this_: this,
                        to_lower_table_addr: &raw const to_lower_table_addr,
                        dst_ptr: &raw const dst_ptr,
                        var_cursor,
                        var_did_change,
                    },
                );
                CodeStubAssembler::build_fast_loop_code_assembler_variable_list::<
                    IntPtrT,
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    &raw const push_vars,
                    start_address,
                    end_address,
                    t.live(),
                    CHAR_SIZE,
                    CodeStubAssembler::NO_LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            // Return the original string if it remained unchanged in order to preserve
            // e.g. internalization and private symbols (such as the preserved object
            // hash) on the source string.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node_word32_t(TypedCodeAssemblerVariable::<Word32T>::value(var_did_change)),
                return_string,
                GotoHint::None,
            );
            function::<*const __policy_storage, *mut TNode<JSAny>>::call(
                return_fct,
                TNode::<JSAny>::from_t_node_string(dst),
            );
        }
        // Call into C for case conversion. The signature is:
        // String convert_one_byte_to_lower(String src, String dst);
        bind!(this, call_c);
        let src = ToDirectStringAssembler::string(to_direct);
        let function_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::intl_convert_one_byte_to_lower(),
        );
        let type_tagged = MachineType::AnyTagged();
        let result = <CodeAssemblerCheckedNode<Object, false>>::to_string_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_node::<String, String>(
                &raw mut (*this).base.base_code_assembler,
                function_addr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_tagged),
                make_pair::<MachineType, TNode<String>>(type_tagged, src),
                make_pair::<MachineType, TNode<String>>(type_tagged, dst),
            ),
            rt::EMPTY.as_ptr(),
        ));
        function::<*const __policy_storage, *mut TNode<JSAny>>::call(
            return_fct,
            TNode::<JSAny>::from_t_node_string(result),
        );
        bind!(this, return_string);
        function::<*const __policy_storage, *mut TNode<JSAny>>::call(
            return_fct,
            TNode::<JSAny>::from_t_node_string(string),
        );
        bind!(this, runtime);
        if matches!(kind, ToLowerCaseKind::ToLocaleLowerCase) {
            function::<*const __policy_storage, *mut TNode<JSAny>>::call(
                return_fct,
                CodeAssembler::call_runtime_function_id_2::<String, JSAny>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringToLocaleLowerCase,
                    TNode::<Object>::from_t_node_context(context),
                    string,
                    maybe_locales,
                ),
            );
        } else {
            function::<*const __policy_storage, *mut TNode<JSAny>>::call(
                return_fct,
                CodeAssembler::call_runtime_object_function_id::<String, JSAny>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::StringToLowerCaseIntl,
                    TNode::<Object>::from_t_node_context(context),
                    string,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToLowerCaseImplClosure {
    pub this_: *mut IntlBuiltinsAssembler,
    pub to_lower_table_addr: *const TNode<ExternalReference>,
    pub dst_ptr: *const TNode<IntPtrT>,
    pub var_cursor: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub var_did_change: *mut TypedCodeAssemblerVariable<Word32T>,
}

impl ToLowerCaseImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, current: TNode<IntPtrT>) {
        let c = CodeAssembler::load_uint8_t(&raw mut (*(*this).this_).base.base_code_assembler, current.to_node_ptr());
        let lower = CodeAssembler::load_with_offset_uint8_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            (*(*this).to_lower_table_addr).to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::change_int32_to_int_ptr(
                &raw mut (*(*this).this_).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint8_t(c),
            )),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*(*this).this_).base.base_code_assembler,
            MachineRepresentation::Word8,
            (*(*this).dst_ptr).to_node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_cursor).to_node_ptr(),
            lower.to_node_ptr(),
        );
        TypedCodeAssemblerVariable::<Word32T>::assign(
            (*this).var_did_change,
            CodeAssembler::word32_or_word32_t(
                &raw mut (*(*this).this_).base.base_code_assembler,
                TNode::<Word32T>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint8_t(c),
                    TNode::<Word32T>::from_t_node_uint8_t(lower),
                )),
                TypedCodeAssemblerVariable::<Word32T>::value((*this).var_did_change),
            ),
        );
        CodeStubAssembler::increment::<IntPtrT>((*this).this_ as *mut CodeStubAssembler, (*this).var_cursor, 1);
    }
}

rt::forward!(ToLowerCaseImplClosure as CallWithArgs<TNode<IntPtrT>, ()>: call(this: *const Self, current: TNode<IntPtrT>) = Self::call);

impl IntlBuiltinsAssembler {
    pub unsafe fn list_format_common(
        this: *mut Self,
        context: TNode<Context>,
        argc: TNode<Int32T>,
        format_func_id: FunctionId,
        method_name: *const i8,
    ) {
        rt::local!(args = CodeStubArguments::construct_int32_t(this as *mut CodeStubAssembler, argc));
        // Label has_list(this);
        // 1. Let lf be this value.
        // 2. If Type(lf) is not Object, throw a TypeError exception.
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        // 3. If lf does not have an [[InitializedListFormat]] internal slot, throw a
        // type_error exception.
        CodeStubAssembler::throw_if_not_instance_type(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_LIST_FORMAT_TYPE,
            method_name,
        );
        let list_format = <CodeAssemblerCheckedNode<Object, true>>::to_js_list_format_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let list = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 0));
        // 4. Let stringList be ? StringListFromIterable(list).
        let string_list = CodeAssembler::call_builtin_object::<Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::StringListFromIterable,
            TNode::<Object>::from_t_node_context(context),
            list,
        );
        // 6. Return ? FormatList(lf, stringList).
        CodeStubArguments::pop_and_return(
            args,
            CodeAssembler::call_runtime_function_id_2::<JSListFormat, JSAny>(
                &raw mut (*this).base.base_code_assembler,
                format_func_id,
                TNode::<Object>::from_t_node_context(context),
                list_format,
                string_list,
            ),
        );
    }
}

impl Generate {
    /// https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
    pub unsafe fn ListFormatPrototypeFormat(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        rt::object!(assembler = ListFormatPrototypeFormatAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ListFormatPrototypeFormat".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            304,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ListFormatPrototypeFormat);
        ListFormatPrototypeFormatAssembler::generate_list_format_prototype_format_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatPrototypeFormatAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl ListFormatPrototypeFormatAssembler {
    pub unsafe fn generate_list_format_prototype_format_impl(this: *mut Self) {
        IntlBuiltinsAssembler::list_format_common(
            this as *mut IntlBuiltinsAssembler,
            Self::parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102::Context,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1746_VALUE.p() }),
            ),
            Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102::JSActualArgumentsCount,
            ),
            FunctionId::FormatList,
            c"Intl.ListFormat.prototype.format".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IntlBuiltinsAssembler::destroy(this as *mut IntlBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::construct(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ListFormatPrototypeFormatAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListFormatPrototypeFormatAssembler) {
        ListFormatPrototypeFormatAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
    pub unsafe fn ListFormatPrototypeFormatToParts(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        rt::object!(assembler = ListFormatPrototypeFormatToPartsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ListFormatPrototypeFormatToParts".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            312,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ListFormatPrototypeFormatToParts,
        );
        ListFormatPrototypeFormatToPartsAssembler::generate_list_format_prototype_format_to_parts_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatPrototypeFormatToPartsAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl ListFormatPrototypeFormatToPartsAssembler {
    pub unsafe fn generate_list_format_prototype_format_to_parts_impl(this: *mut Self) {
        IntlBuiltinsAssembler::list_format_common(
            this as *mut IntlBuiltinsAssembler,
            Self::parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101::Context,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_438_VALUE.p() }),
            ),
            Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101::JSActualArgumentsCount,
            ),
            FunctionId::FormatListToParts,
            c"Intl.ListFormat.prototype.formatToParts".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IntlBuiltinsAssembler::destroy(this as *mut IntlBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::construct(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ListFormatPrototypeFormatToPartsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListFormatPrototypeFormatToPartsAssembler) {
        ListFormatPrototypeFormatToPartsAssembler::destroy(this)
    }
}
