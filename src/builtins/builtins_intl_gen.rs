// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_fn_12ddf, __Cr_function_fn_dc6de};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor,
    Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices,
    Builtin_ListFormatPrototypeFormat_InterfaceDescriptor,
    Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices,
    Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor,
    Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices,
    Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor,
    Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_00c5f, __Cr_source_location___impl_value_06cfd,
    __Cr_source_location___impl_value_17834, __Cr_source_location___impl_value_1ed5c26f3d8a6e53,
    __Cr_source_location___impl_value_582d5, __Cr_source_location___impl_value_b3109,
    __Cr_source_location___impl_value_e70fb, __Cr_source_location___impl_value_e84c5,
    __Cr_source_location___impl_value_ea4ce, __Cr_source_location___impl_value_faabd,
};
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_IntPtrT;
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, ToDirectStringAssembler, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    StringToLowerCaseIntlDescriptor, StringToLowerCaseIntlDescriptor_ParameterIndices,
    WasmStringToLowerCaseIntlDescriptor, WasmStringToLowerCaseIntlDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf, TNode, Uint16T, Uint32T, Uint8T, UintPtrT, Word32T,
    WordT,
};
use crate::src::common::globals::{goto_hint, kCharSize};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::Intl_kCaseMappingSpecialLocales;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqOneByteString, String_};
use crate::src::objects::union::{JSAny, MaybeObject, internal_Union_e13b5};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl IntlBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn PointerToSeqStringData(this: *mut Self, seq_string: TNode<String_>) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::BitcastTaggedToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<String_>(seq_string),
            ),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag) as isize,
            ),
        )
    }

    #[inline]
    pub unsafe fn GetChar(this: *mut Self, seq_string: TNode<SeqOneByteString>, index: i32) -> TNode<Uint8T> {
        let effective_offset = (SeqOneByteString::OffsetOfDataStart_SeqOneByteString() as usize)
            .wrapping_add(size_of::<u8>().wrapping_mul(index as usize))
            .wrapping_sub(kHeapObjectTag as usize);
        CodeAssembler::Load_Uint8T_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            seq_string.to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                effective_offset as isize,
            )),
        )
    }

    /// Jumps to {target} if the first two characters of {seq_string} equal
    /// {pattern} ignoring case.
    #[inline]
    pub unsafe fn JumpIfStartsWithIgnoreCase(
        this: *mut Self,
        seq_string: TNode<SeqOneByteString>,
        pattern: basic_string_view<i8, char_traits_i8>,
        target: *mut CodeAssemblerLabel,
    ) {
        let effective_offset =
            SeqOneByteString::OffsetOfDataStart_SeqOneByteString().wrapping_sub(kHeapObjectTag) as usize;
        let raw = CodeAssembler::Load_Uint16T_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            seq_string.to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                effective_offset as isize,
            )),
        );
        let raw_pattern = (*pattern.op_index(0) as i32).wrapping_add((*pattern.op_index(1) as i32) << 8);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32Or_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(raw),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0x2020),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    raw_pattern,
                )),
            )),
            target,
            goto_hint::kNone,
        );
    }

    #[inline]
    pub unsafe fn IsNonAlpha(this: *mut Self, character: TNode<Uint8T>) -> TNode<BoolT> {
        CodeAssembler::Uint32GreaterThan(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Sub(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32Or_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Int32T>::new_T::<Uint8T>(character),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0x20),
                ),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'a' as i32),
            )),
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                b'z' as i32 - b'a' as i32,
            )),
        )
    }
}

pub type IntlBuiltinsAssembler_ToLowerCaseKind = i32;
pub mod intl_builtins_assembler_to_lower_case_kind {
    pub const kToLowerCase: i32 = 0;
    pub const kToLocaleLowerCase: i32 = 1;
}

impl Generate {
    pub unsafe fn StringToLowerCaseIntl(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StringToLowerCaseIntlAssembler);
        StringToLowerCaseIntlAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringToLowerCaseIntl".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            83,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringToLowerCaseIntl);
        StringToLowerCaseIntlAssembler::GenerateStringToLowerCaseIntlImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl rt::Destroy for StringToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToLowerCaseIntlAssembler) { StringToLowerCaseIntlAssembler::dtor(this) }
}

impl StringToLowerCaseIntlAssembler {
    pub unsafe fn GenerateStringToLowerCaseIntlImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            StringToLowerCaseIntlDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e70fb.p() }),
        );
        let string = Self::Parameter_String_(
            this,
            StringToLowerCaseIntlDescriptor::kString,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00c5f.p() }),
        );
        // maybe_locales
        {
            rt::temp!(t_1, __Cr_function_fn_12ddf);
            IntlBuiltinsAssembler::ToLowerCaseImpl(
                this as *mut IntlBuiltinsAssembler,
                string,
                TNode::<Object>::new(),
                context,
                intl_builtins_assembler_to_lower_case_kind::kToLowerCase,
                {
                    __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_f224a(
                        t_1.p(),
                        StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda { this_: this },
                    );
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: StringToLowerCaseIntlDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: StringToLowerCaseIntlDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::ctor(this as *mut IntlBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IntlBuiltinsAssembler::dtor(this as *mut IntlBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda {
    pub this_: *mut StringToLowerCaseIntlAssembler,
}

impl StringToLowerCaseIntlAssembler_GenerateStringToLowerCaseIntlImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ret_: TNode<Object>) {
        CodeAssembler::Return_TNode_Object(&raw mut (*(*this).this_).base.base.base_CodeAssembler, ret_);
    }
}

impl Generate {
    pub unsafe fn WasmStringToLowerCaseIntl(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WasmStringToLowerCaseIntlAssembler);
        WasmStringToLowerCaseIntlAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmStringToLowerCaseIntl".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            92,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmStringToLowerCaseIntl);
        WasmStringToLowerCaseIntlAssembler::GenerateWasmStringToLowerCaseIntlImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl rt::Destroy for WasmStringToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmStringToLowerCaseIntlAssembler) { WasmStringToLowerCaseIntlAssembler::dtor(this) }
}

impl WasmStringToLowerCaseIntlAssembler {
    pub unsafe fn GenerateWasmStringToLowerCaseIntlImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            WasmStringToLowerCaseIntlDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ed5c26f3d8a6e53.p() }),
        );
        let string = Self::Parameter_String_(
            this,
            WasmStringToLowerCaseIntlDescriptor::kString,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_faabd.p() }),
        );
        // maybe_locales
        {
            rt::temp!(t_1, __Cr_function_fn_12ddf);
            IntlBuiltinsAssembler::ToLowerCaseImpl(
                this as *mut IntlBuiltinsAssembler,
                string,
                TNode::<Object>::new(),
                context,
                intl_builtins_assembler_to_lower_case_kind::kToLowerCase,
                {
                    __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_dbf4d(
                        t_1.p(),
                        WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda { this_: this },
                    );
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: WasmStringToLowerCaseIntlDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: WasmStringToLowerCaseIntlDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::ctor(this as *mut IntlBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IntlBuiltinsAssembler::dtor(this as *mut IntlBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda {
    pub this_: *mut WasmStringToLowerCaseIntlAssembler,
}

impl WasmStringToLowerCaseIntlAssembler_GenerateWasmStringToLowerCaseIntlImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ret_: TNode<Object>) {
        CodeAssembler::Return_TNode_Object(&raw mut (*(*this).this_).base.base.base_CodeAssembler, ret_);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-string.prototype.tolowercase
    pub unsafe fn StringPrototypeToLowerCaseIntl(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        rt::local!(assembler, StringPrototypeToLowerCaseIntlAssembler);
        StringPrototypeToLowerCaseIntlAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeToLowerCaseIntl".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            106,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringPrototypeToLowerCaseIntl);
        StringPrototypeToLowerCaseIntlAssembler::GenerateStringPrototypeToLowerCaseIntlImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLowerCaseIntlAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl rt::Destroy for StringPrototypeToLowerCaseIntlAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeToLowerCaseIntlAssembler) {
        StringPrototypeToLowerCaseIntlAssembler::dtor(this)
    }
}

impl StringPrototypeToLowerCaseIntlAssembler {
    pub unsafe fn GenerateStringPrototypeToLowerCaseIntlImpl(this: *mut Self) {
        let maybe_string = Self::Parameter_Object(
            this,
            Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17834.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_582d5.p() }),
        );
        let string = CodeStubAssembler::ToThisString(
            &raw mut (*this).base.base,
            context,
            maybe_string,
            c"String.prototype.toLowerCase".as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin::<String_>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::StringToLowerCaseIntl,
                TNode::<Object>::new_T::<Context>(context),
                string,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::ctor(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-string.prototype.tolowercase
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IntlBuiltinsAssembler::dtor(this as *mut IntlBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    pub unsafe fn StringPrototypeToLocaleLowerCase(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        rt::local!(assembler, StringPrototypeToLocaleLowerCaseAssembler);
        StringPrototypeToLocaleLowerCaseAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringPrototypeToLocaleLowerCase".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            117,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::StringPrototypeToLocaleLowerCase,
        );
        StringPrototypeToLocaleLowerCaseAssembler::GenerateStringPrototypeToLocaleLowerCaseImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLocaleLowerCaseAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl rt::Destroy for StringPrototypeToLocaleLowerCaseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringPrototypeToLocaleLowerCaseAssembler) {
        StringPrototypeToLocaleLowerCaseAssembler::dtor(this)
    }
}

impl StringPrototypeToLocaleLowerCaseAssembler {
    pub unsafe fn GenerateStringPrototypeToLocaleLowerCaseImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let maybe_string = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let context = Self::Parameter_Context(
            this,
            Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e84c5.p() }),
        );
        let maybe_locales = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, 0));
        let string = CodeStubAssembler::ToThisString(
            &raw mut (*this).base.base,
            context,
            maybe_string,
            c"String.prototype.toLocaleLowerCase".as_ptr(),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_12ddf);
            __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_8cb93(
                t_1.p(),
                StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda { args },
            );
            IntlBuiltinsAssembler::ToLowerCaseImpl(
                this as *mut IntlBuiltinsAssembler,
                string,
                maybe_locales,
                context,
                intl_builtins_assembler_to_lower_case_kind::kToLocaleLowerCase,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::ctor(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IntlBuiltinsAssembler::dtor(this as *mut IntlBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda {
    pub args: *mut CodeStubArguments,
}

impl StringPrototypeToLocaleLowerCaseAssembler_GenerateStringPrototypeToLocaleLowerCaseImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ret_: TNode<JSAny>) { CodeStubArguments::PopAndReturn((*this).args, ret_); }
}

impl IntlBuiltinsAssembler {
    /// This needs a Context because it can throw, because there is one case where
    /// it can grow the string's length: "\u0130".toLowerCase().length == 2.
    pub unsafe fn ToLowerCaseImpl(
        this: *mut Self,
        string: TNode<String_>,
        maybe_locales: TNode<Object>,
        context: TNode<Context>,
        kind: IntlBuiltinsAssembler_ToLowerCaseKind,
        ReturnFct: *mut __Cr_function_fn_12ddf,
    ) {
        rt::local!(call_c, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_c, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _call_c = rt::guard(call_c);
        rt::local!(return_string, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_string,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_string = rt::guard(return_string);
        rt::local!(runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _runtime = rt::guard(runtime);
        // Unpack strings if possible, and bail to runtime unless we get a one-byte
        // flat string.
        rt::local!(to_direct, ToDirectStringAssembler);
        ToDirectStringAssembler::ctor(
            to_direct,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            string,
            <Flags<u32>>::base_new_T_a7beb(ToDirectStringAssembler::kDontUnpackSlicedStrings),
        );
        let _to_direct = rt::guard(to_direct);
        ToDirectStringAssembler::TryToDirect(to_direct, runtime);
        if kind == intl_builtins_assembler_to_lower_case_kind::kToLocaleLowerCase {
            rt::local!(fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(fast, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _fast = rt::guard(fast);
            rt::local!(check_locale, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_locale,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_locale = rt::guard(check_locale);
            rt::local!(is_undefined, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                is_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _is_undefined = rt::guard(is_undefined);
            // Check for fast locales.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    maybe_locales,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea4ce.p() }),
                )),
                is_undefined,
                goto_hint::kNone,
            );
            // Passing a Smi as locales requires performing a ToObject conversion
            // followed by reading the length property and the "indexed" properties of
            // it until a valid locale is found.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(maybe_locales),
                )),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            maybe_locales,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSeqOneByteString(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            maybe_locales,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                runtime,
                goto_hint::kNone,
            );
            let locale =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_SeqOneByteString(&mut CodeAssembler::Cast_T::<
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_locales,
                    rt::EMPTY.as_ptr(),
                ));
            let locale_length = CodeStubAssembler::LoadStringLengthAsWord32(
                this as *mut CodeStubAssembler,
                TNode::<String_>::new_T::<SeqOneByteString>(locale),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(locale_length),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        2,
                    )),
                )),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(Self::IsNonAlpha(this, Self::GetChar(this, locale, 0))),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(Self::IsNonAlpha(this, Self::GetChar(this, locale, 1))),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(locale_length),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        2,
                    )),
                )),
                check_locale,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(locale_length),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        5,
                    )),
                )),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint8T>(Self::GetChar(this, locale, 2)),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        b'-' as i32,
                    )),
                )),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(Self::IsNonAlpha(this, Self::GetChar(this, locale, 3))),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(Self::IsNonAlpha(this, Self::GetChar(this, locale, 4))),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_locale);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_undefined);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint8T>(CodeAssembler::Load_Uint8T(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::IsolateField(
                            &raw mut (*this).base.base_CodeAssembler,
                            isolate_field_id::kDefaultLocaleMayRequireSpecialCaseMapping,
                        )
                        .to_Node_ptr(),
                    )),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                runtime,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, fast);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_locale);
            for special_locale in rt::values_in(Intl_kCaseMappingSpecialLocales.p()) {
                Self::JumpIfStartsWithIgnoreCase(this, locale, special_locale, runtime);
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, fast);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fast);
        }
        // Early exit on empty string.
        let length = CodeStubAssembler::LoadStringLengthAsWord32(this as *mut CodeStubAssembler, string);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(length),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            return_string,
            goto_hint::kNone,
        );
        let is_one_byte = ToDirectStringAssembler::IsOneByte(to_direct);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(is_one_byte),
            runtime,
            goto_hint::kNone,
        );
        // For short strings, do the conversion in CSA through the lookup table.

        let dst = TNode::<String_>::new_T::<internal_Union_e13b5<SeqOneByteString, String_>>(
            TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                length,
            ),
        );
        let kMaxShortStringLength: i32 = 24; // Determined empirically.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(length),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kMaxShortStringLength as u32,
                )),
            )),
            call_c,
            goto_hint::kNone,
        );
        {
            // The allocation above may have internalized a shared source, forwarding
            // it to a ThinString or freeing an external resource. The loop below would
            // read that through a stale raw pointer, so bail out instead. {call_c}
            // re-resolves the source and needs no such check.
            ToDirectStringAssembler::BailIfTransitioned(to_direct, runtime);
            let dst_ptr = Self::PointerToSeqStringData(this, dst);
            rt::local!(var_cursor, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_cursor,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_cursor = rt::guard(var_cursor);
            let start_address = CodeAssembler::ReinterpretCast::<IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                ToDirectStringAssembler::PointerToData(to_direct, call_c).to_Node_ptr(),
            );
            let end_address = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(start_address),
                    TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(length),
                    )),
                ),
            );
            let to_lower_table_addr = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::intl_to_latin1_lower_table(),
            );
            rt::local!(var_did_change, TypedCodeAssemblerVariable<Word32T>);
            TypedCodeAssemblerVariable::<Word32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
                var_did_change,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_did_change = rt::guard(var_did_change);
            let push_vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_cursor as *mut CodeAssemblerVariable, var_did_change as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            {
                rt::temp!(t_1, __Cr_function_fn_dc6de);
                __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_9dc63(
                    t_1.p(),
                    IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda {
                        this_: this,
                        to_lower_table_addr: &raw const to_lower_table_addr,
                        dst_ptr: &raw const dst_ptr,
                        var_cursor,
                        var_did_change,
                    },
                );
                CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                    this as *mut CodeStubAssembler,
                    &raw const push_vars,
                    start_address,
                    end_address,
                    t_1.live(),
                    kCharSize,
                    CodeStubAssembler::kNoLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
            // Return the original string if it remained unchanged in order to preserve
            // e.g. internalization and private symbols (such as the preserved object
            // hash) on the source string.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<Word32T>(TypedCodeAssemblerVariable::<Word32T>::value(var_did_change)),
                return_string,
                goto_hint::kNone,
            );
            __Cr_function_fn_12ddf::__Cr_call_T_const_031c3(ReturnFct, TNode::<JSAny>::new_T::<String_>(dst));
        }
        // Call into C for case conversion. The signature is:
        // String ConvertOneByteToLower(String src, String dst);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_c);
        let src = ToDirectStringAssembler::string(to_direct);
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::intl_convert_one_byte_to_lower(),
        );
        let type_tagged = MachineType::AnyTagged();
        let result = <CodeAssembler_CheckedNode<Object, false>>::to_TNode_String_(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<String_, String_>(
                &raw mut (*this).base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_tagged),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<String_>>(type_tagged, src),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<String_>>(type_tagged, dst),
            ),
            rt::EMPTY.as_ptr(),
        ));
        __Cr_function_fn_12ddf::__Cr_call_T_const_031c3(ReturnFct, TNode::<JSAny>::new_T::<String_>(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_string);
        __Cr_function_fn_12ddf::__Cr_call_T_const_031c3(ReturnFct, TNode::<JSAny>::new_T::<String_>(string));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime);
        if kind == intl_builtins_assembler_to_lower_case_kind::kToLocaleLowerCase {
            __Cr_function_fn_12ddf::__Cr_call_T_const_031c3(
                ReturnFct,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<String_, JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringToLocaleLowerCase,
                    TNode::<Object>::new_T::<Context>(context),
                    string,
                    maybe_locales,
                ),
            );
        } else {
            __Cr_function_fn_12ddf::__Cr_call_T_const_031c3(
                ReturnFct,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<String_, JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kStringToLowerCaseIntl,
                    TNode::<Object>::new_T::<Context>(context),
                    string,
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda {
    pub this_: *mut IntlBuiltinsAssembler,
    pub to_lower_table_addr: *const TNode<ExternalReference>,
    pub dst_ptr: *const TNode<IntPtrT>,
    pub var_cursor: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub var_did_change: *mut TypedCodeAssemblerVariable<Word32T>,
}

impl IntlBuiltinsAssembler_ToLowerCaseImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current: TNode<IntPtrT>) {
        let c = CodeAssembler::Load_Uint8T(&raw mut (*(*this).this_).base.base_CodeAssembler, current.to_Node_ptr());
        let lower = CodeAssembler::Load_Uint8T_TNode_WordT(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*(*this).to_lower_table_addr).to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::ChangeInt32ToIntPtr(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint8T>(c),
            )),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            machine_representation::kWord8,
            (*(*this).dst_ptr).to_Node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_cursor).to_Node_ptr(),
            lower.to_Node_ptr(),
        );
        TypedCodeAssemblerVariable::<Word32T>::op_assign(
            (*this).var_did_change,
            CodeAssembler::Word32Or_TNode_Word32T(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint8T>(c),
                    TNode::<Word32T>::new_T::<Uint8T>(lower),
                )),
                TypedCodeAssemblerVariable::<Word32T>::value((*this).var_did_change),
            ),
        );
        CodeStubAssembler::Increment_IntPtrT((*this).this_ as *mut CodeStubAssembler, (*this).var_cursor, 1);
    }
}

impl IntlBuiltinsAssembler {
    pub unsafe fn ListFormatCommon(
        this: *mut Self,
        context: TNode<Context>,
        argc: TNode<Int32T>,
        format_func_id: Runtime_FunctionId,
        method_name: *const i8,
    ) {
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, this as *mut CodeStubAssembler, argc);
        // Label has_list(this);
        // 1. Let lf be this value.
        // 2. If Type(lf) is not Object, throw a TypeError exception.
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        // 3. If lf does not have an [[InitializedListFormat]] internal slot, throw a
        // TypeError exception.
        CodeStubAssembler::ThrowIfNotInstanceType(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_LIST_FORMAT_TYPE,
            method_name,
        );
        let list_format = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSListFormat_JSListFormat(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let list = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, 0));
        // 4. Let stringList be ? StringListFromIterable(list).
        let string_list = CodeAssembler::CallBuiltin::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StringListFromIterable,
            TNode::<Object>::new_T::<Context>(context),
            list,
        );
        // 6. Return ? FormatList(lf, stringList).
        CodeStubArguments::PopAndReturn(
            args,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<JSListFormat, JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                format_func_id,
                TNode::<Object>::new_T::<Context>(context),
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
        rt::local!(assembler, ListFormatPrototypeFormatAssembler);
        ListFormatPrototypeFormatAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ListFormatPrototypeFormat".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            304,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ListFormatPrototypeFormat);
        ListFormatPrototypeFormatAssembler::GenerateListFormatPrototypeFormatImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatPrototypeFormatAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl rt::Destroy for ListFormatPrototypeFormatAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListFormatPrototypeFormatAssembler) { ListFormatPrototypeFormatAssembler::dtor(this) }
}

impl ListFormatPrototypeFormatAssembler {
    pub unsafe fn GenerateListFormatPrototypeFormatImpl(this: *mut Self) {
        IntlBuiltinsAssembler::ListFormatCommon(
            this as *mut IntlBuiltinsAssembler,
            Self::Parameter_Context(
                this,
                Builtin_ListFormatPrototypeFormat_InterfaceDescriptor::kContext,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_06cfd.p() }),
            ),
            Self::UncheckedParameter_Int32T(
                this,
                Builtin_ListFormatPrototypeFormat_InterfaceDescriptor::kJSActualArgumentsCount,
            ),
            Runtime::kFormatList,
            c"Intl.ListFormat.prototype.format".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::ctor(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.format
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IntlBuiltinsAssembler::dtor(this as *mut IntlBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
    pub unsafe fn ListFormatPrototypeFormatToParts(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        rt::local!(assembler, ListFormatPrototypeFormatToPartsAssembler);
        ListFormatPrototypeFormatToPartsAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ListFormatPrototypeFormatToParts".as_ptr(),
            c"../../src/builtins/builtins-intl-gen.cc".as_ptr(),
            312,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ListFormatPrototypeFormatToParts,
        );
        ListFormatPrototypeFormatToPartsAssembler::GenerateListFormatPrototypeFormatToPartsImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatPrototypeFormatToPartsAssembler {
    pub base: IntlBuiltinsAssembler,
}

impl rt::Destroy for ListFormatPrototypeFormatToPartsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListFormatPrototypeFormatToPartsAssembler) {
        ListFormatPrototypeFormatToPartsAssembler::dtor(this)
    }
}

impl ListFormatPrototypeFormatToPartsAssembler {
    pub unsafe fn GenerateListFormatPrototypeFormatToPartsImpl(this: *mut Self) {
        IntlBuiltinsAssembler::ListFormatCommon(
            this as *mut IntlBuiltinsAssembler,
            Self::Parameter_Context(
                this,
                Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor::kContext,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3109.p() }),
            ),
            Self::UncheckedParameter_Int32T(
                this,
                Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor::kJSActualArgumentsCount,
            ),
            Runtime::kFormatListToParts,
            c"Intl.ListFormat.prototype.formatToParts".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IntlBuiltinsAssembler::ctor(this as *mut IntlBuiltinsAssembler, state);
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma402/#sec-intl-list-format.prototype.formattoparts
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IntlBuiltinsAssembler::dtor(this as *mut IntlBuiltinsAssembler); }
}
