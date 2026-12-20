// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-handler-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_9aa36, __policy_storage};
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_01216, __Cr_source_location___impl_value_013b2,
    __Cr_source_location___impl_value_08f3a, __Cr_source_location___impl_value_09f36,
    __Cr_source_location___impl_value_0ab52, __Cr_source_location___impl_value_0bbea,
    __Cr_source_location___impl_value_0d707, __Cr_source_location___impl_value_0d7e6,
    __Cr_source_location___impl_value_183f2, __Cr_source_location___impl_value_221e8,
    __Cr_source_location___impl_value_261c7, __Cr_source_location___impl_value_27923,
    __Cr_source_location___impl_value_2d57a, __Cr_source_location___impl_value_3142e,
    __Cr_source_location___impl_value_39902, __Cr_source_location___impl_value_42b64,
    __Cr_source_location___impl_value_485cd, __Cr_source_location___impl_value_48f31,
    __Cr_source_location___impl_value_49d01, __Cr_source_location___impl_value_4c9c1,
    __Cr_source_location___impl_value_510f8, __Cr_source_location___impl_value_568ec,
    __Cr_source_location___impl_value_56ef7, __Cr_source_location___impl_value_60b4f,
    __Cr_source_location___impl_value_61d2c, __Cr_source_location___impl_value_652de,
    __Cr_source_location___impl_value_6eda0, __Cr_source_location___impl_value_7617c,
    __Cr_source_location___impl_value_7c2c3, __Cr_source_location___impl_value_8b9a7,
    __Cr_source_location___impl_value_8e855, __Cr_source_location___impl_value_97b28,
    __Cr_source_location___impl_value_9b31d, __Cr_source_location___impl_value_a12b4,
    __Cr_source_location___impl_value_a20f0, __Cr_source_location___impl_value_a51e6,
    __Cr_source_location___impl_value_a536c, __Cr_source_location___impl_value_a648c,
    __Cr_source_location___impl_value_ab3fd, __Cr_source_location___impl_value_ac1c2,
    __Cr_source_location___impl_value_ad4c2, __Cr_source_location___impl_value_b5e10,
    __Cr_source_location___impl_value_b853e, __Cr_source_location___impl_value_b8662,
    __Cr_source_location___impl_value_be1cd, __Cr_source_location___impl_value_bfc9c,
    __Cr_source_location___impl_value_c50e2, __Cr_source_location___impl_value_c603e,
    __Cr_source_location___impl_value_c9e60, __Cr_source_location___impl_value_d870c,
    __Cr_source_location___impl_value_da926, __Cr_source_location___impl_value_e02b0,
    __Cr_source_location___impl_value_e7f62, __Cr_source_location___impl_value_e9162,
    __Cr_source_location___impl_value_ec1bc, __Cr_source_location___impl_value_fda2f,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{
    LoadWithVectorDescriptor, LoadWithVectorDescriptor_ParameterIndices, StoreTransitionDescriptor,
    StoreWithVectorDescriptor, StoreWithVectorDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{BoolT, Int32T, IntegralT, PhiMachineRepresentationOf_Object, TNode};
use crate::src::common::globals::{
    KeyedAccessStoreMode, StoreModeSupportsTypeArray, branch_hint, kBitsPerByte, keyed_access_store_mode,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable,
};
use crate::src::flags::flags::FlagValues;
use crate::src::ic::keyed_store_generic::{
    DefineKeyedOwnGenericGenerator, DefineNamedOwnICNoFeedbackGenerator, KeyedStoreMegamorphicGenerator,
    StoreICNoFeedbackGenerator,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS,
    INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsTypedArrayOrRabGsabTypedArrayElementsKind, PACKED_DOUBLE_ELEMENTS,
    PACKED_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS, PACKED_SEALED_ELEMENTS, PACKED_SMI_ELEMENTS,
    RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS,
    RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS,
    RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS,
    UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::Runtime;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl HandlerBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}

impl Generate {
    pub unsafe fn LoadIC_StringLength(state: *mut CodeAssemblerState) {
        rt::local!(assembler, LoadIC_StringLengthAssembler);
        LoadIC_StringLengthAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LoadIC_StringLength".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            46,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::LoadIC_StringLength);
        LoadIC_StringLengthAssembler::GenerateLoadIC_StringLengthImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC_StringLengthAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LoadIC_StringLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIC_StringLengthAssembler) { LoadIC_StringLengthAssembler::dtor(this) }
}

impl LoadIC_StringLengthAssembler {
    pub unsafe fn GenerateLoadIC_StringLengthImpl(this: *mut Self) {
        let string = Self::Parameter_String_(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56ef7.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::LoadStringLengthAsSmi(
                this as *mut CodeStubAssembler,
                string,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn LoadIC_StringWrapperLength(state: *mut CodeAssemblerState) {
        rt::local!(assembler, LoadIC_StringWrapperLengthAssembler);
        LoadIC_StringWrapperLengthAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LoadIC_StringWrapperLength".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            51,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::LoadIC_StringWrapperLength);
        LoadIC_StringWrapperLengthAssembler::GenerateLoadIC_StringWrapperLengthImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC_StringWrapperLengthAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LoadIC_StringWrapperLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIC_StringWrapperLengthAssembler) {
        LoadIC_StringWrapperLengthAssembler::dtor(this)
    }
}

impl LoadIC_StringWrapperLengthAssembler {
    pub unsafe fn GenerateLoadIC_StringWrapperLengthImpl(this: *mut Self) {
        let value = Self::Parameter_JSPrimitiveWrapper(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ec1bc.p() }),
        );
        let string = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadJSPrimitiveWrapperValue(this as *mut CodeStubAssembler, value),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::LoadStringLengthAsSmi(
                this as *mut CodeStubAssembler,
                string,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_JSPrimitiveWrapper(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSPrimitiveWrapper> {
        CodeAssembler::Parameter_JSPrimitiveWrapper(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        KeyedStoreMegamorphicGenerator::Generate(state);
    }

    pub unsafe fn DefineKeyedOwnIC_Megamorphic(state: *mut CodeAssemblerState) {
        DefineKeyedOwnGenericGenerator::Generate(state);
    }

    pub unsafe fn StoreIC_NoFeedback(state: *mut CodeAssemblerState) { StoreICNoFeedbackGenerator::Generate(state); }

    /// For the "no feedback" case, we don't need to distinguish between "in literal"
    /// and "not in literal".
    pub unsafe fn DefineNamedOwnIC_NoFeedback(state: *mut CodeAssemblerState) {
        DefineNamedOwnICNoFeedbackGenerator::Generate(state);
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn DispatchForElementsKindTransition(
        this: *mut Self,
        from_kind: TNode<Int32T>,
        to_kind: TNode<Int32T>,
        case_function: *const __Cr_function_fn_9aa36,
    ) {
        const { assert!(size_of::<ElementsKind>() == size_of::<u8>()) };
        rt::local!(next, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _next = rt::guard(next);
        rt::local!(if_unknown_type, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_unknown_type,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_unknown_type = rt::guard(if_unknown_type);
        let mut combined_elements_kinds: [i32; 12] = [
            ((PACKED_SMI_ELEMENTS as i32) << kBitsPerByte) | HOLEY_SMI_ELEMENTS as i32,
            ((PACKED_SMI_ELEMENTS as i32) << kBitsPerByte) | PACKED_DOUBLE_ELEMENTS as i32,
            ((PACKED_SMI_ELEMENTS as i32) << kBitsPerByte) | HOLEY_DOUBLE_ELEMENTS as i32,
            ((PACKED_SMI_ELEMENTS as i32) << kBitsPerByte) | PACKED_ELEMENTS as i32,
            ((PACKED_SMI_ELEMENTS as i32) << kBitsPerByte) | HOLEY_ELEMENTS as i32,
            ((HOLEY_SMI_ELEMENTS as i32) << kBitsPerByte) | HOLEY_DOUBLE_ELEMENTS as i32,
            ((HOLEY_SMI_ELEMENTS as i32) << kBitsPerByte) | HOLEY_ELEMENTS as i32,
            ((PACKED_DOUBLE_ELEMENTS as i32) << kBitsPerByte) | HOLEY_DOUBLE_ELEMENTS as i32,
            ((PACKED_DOUBLE_ELEMENTS as i32) << kBitsPerByte) | PACKED_ELEMENTS as i32,
            ((PACKED_DOUBLE_ELEMENTS as i32) << kBitsPerByte) | HOLEY_ELEMENTS as i32,
            ((HOLEY_DOUBLE_ELEMENTS as i32) << kBitsPerByte) | HOLEY_ELEMENTS as i32,
            ((PACKED_ELEMENTS as i32) << kBitsPerByte) | HOLEY_ELEMENTS as i32,
        ];
        rt::local!(if_PACKED_SMI_ELEMENTS_HOLEY_SMI_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SMI_ELEMENTS_HOLEY_SMI_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SMI_ELEMENTS_HOLEY_SMI_ELEMENTS = rt::guard(if_PACKED_SMI_ELEMENTS_HOLEY_SMI_ELEMENTS);
        rt::local!(if_PACKED_SMI_ELEMENTS_PACKED_DOUBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SMI_ELEMENTS_PACKED_DOUBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SMI_ELEMENTS_PACKED_DOUBLE_ELEMENTS = rt::guard(if_PACKED_SMI_ELEMENTS_PACKED_DOUBLE_ELEMENTS);
        rt::local!(if_PACKED_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS = rt::guard(if_PACKED_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS);
        rt::local!(if_PACKED_SMI_ELEMENTS_PACKED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SMI_ELEMENTS_PACKED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SMI_ELEMENTS_PACKED_ELEMENTS = rt::guard(if_PACKED_SMI_ELEMENTS_PACKED_ELEMENTS);
        rt::local!(if_PACKED_SMI_ELEMENTS_HOLEY_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SMI_ELEMENTS_HOLEY_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SMI_ELEMENTS_HOLEY_ELEMENTS = rt::guard(if_PACKED_SMI_ELEMENTS_HOLEY_ELEMENTS);
        rt::local!(if_HOLEY_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS = rt::guard(if_HOLEY_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS);
        rt::local!(if_HOLEY_SMI_ELEMENTS_HOLEY_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_SMI_ELEMENTS_HOLEY_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_SMI_ELEMENTS_HOLEY_ELEMENTS = rt::guard(if_HOLEY_SMI_ELEMENTS_HOLEY_ELEMENTS);
        rt::local!(if_PACKED_DOUBLE_ELEMENTS_HOLEY_DOUBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_DOUBLE_ELEMENTS_HOLEY_DOUBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_DOUBLE_ELEMENTS_HOLEY_DOUBLE_ELEMENTS =
            rt::guard(if_PACKED_DOUBLE_ELEMENTS_HOLEY_DOUBLE_ELEMENTS);
        rt::local!(if_PACKED_DOUBLE_ELEMENTS_PACKED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_DOUBLE_ELEMENTS_PACKED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_DOUBLE_ELEMENTS_PACKED_ELEMENTS = rt::guard(if_PACKED_DOUBLE_ELEMENTS_PACKED_ELEMENTS);
        rt::local!(if_PACKED_DOUBLE_ELEMENTS_HOLEY_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_DOUBLE_ELEMENTS_HOLEY_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_DOUBLE_ELEMENTS_HOLEY_ELEMENTS = rt::guard(if_PACKED_DOUBLE_ELEMENTS_HOLEY_ELEMENTS);
        rt::local!(if_HOLEY_DOUBLE_ELEMENTS_HOLEY_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_DOUBLE_ELEMENTS_HOLEY_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_DOUBLE_ELEMENTS_HOLEY_ELEMENTS = rt::guard(if_HOLEY_DOUBLE_ELEMENTS_HOLEY_ELEMENTS);
        rt::local!(if_PACKED_ELEMENTS_HOLEY_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_ELEMENTS_HOLEY_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_ELEMENTS_HOLEY_ELEMENTS = rt::guard(if_PACKED_ELEMENTS_HOLEY_ELEMENTS);
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
            if_PACKED_SMI_ELEMENTS_HOLEY_SMI_ELEMENTS,
            if_PACKED_SMI_ELEMENTS_PACKED_DOUBLE_ELEMENTS,
            if_PACKED_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS,
            if_PACKED_SMI_ELEMENTS_PACKED_ELEMENTS,
            if_PACKED_SMI_ELEMENTS_HOLEY_ELEMENTS,
            if_HOLEY_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS,
            if_HOLEY_SMI_ELEMENTS_HOLEY_ELEMENTS,
            if_PACKED_DOUBLE_ELEMENTS_HOLEY_DOUBLE_ELEMENTS,
            if_PACKED_DOUBLE_ELEMENTS_PACKED_ELEMENTS,
            if_PACKED_DOUBLE_ELEMENTS_HOLEY_ELEMENTS,
            if_HOLEY_DOUBLE_ELEMENTS_HOLEY_ELEMENTS,
            if_PACKED_ELEMENTS_HOLEY_ELEMENTS,
        ];
        let combined_elements_kind = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32Shl_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                from_kind,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kBitsPerByte),
            ),
            to_kind,
        );
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            combined_elements_kind.to_Node_ptr(),
            if_unknown_type,
            &raw mut combined_elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const combined_elements_kinds),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SMI_ELEMENTS_HOLEY_SMI_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_SMI_ELEMENTS, HOLEY_SMI_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SMI_ELEMENTS_PACKED_DOUBLE_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_SMI_ELEMENTS, PACKED_DOUBLE_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_SMI_ELEMENTS, HOLEY_DOUBLE_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SMI_ELEMENTS_PACKED_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_SMI_ELEMENTS, PACKED_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SMI_ELEMENTS_HOLEY_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_SMI_ELEMENTS, HOLEY_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_SMI_ELEMENTS_HOLEY_DOUBLE_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, HOLEY_SMI_ELEMENTS, HOLEY_DOUBLE_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_SMI_ELEMENTS_HOLEY_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, HOLEY_SMI_ELEMENTS, HOLEY_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_DOUBLE_ELEMENTS_HOLEY_DOUBLE_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_DOUBLE_ELEMENTS, HOLEY_DOUBLE_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_DOUBLE_ELEMENTS_PACKED_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_DOUBLE_ELEMENTS_HOLEY_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_DOUBLE_ELEMENTS, HOLEY_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_DOUBLE_ELEMENTS_HOLEY_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_ELEMENTS_HOLEY_ELEMENTS);
        __Cr_function_fn_9aa36::__Cr_call_T_T_const_0e045(case_function, PACKED_ELEMENTS, HOLEY_ELEMENTS);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_unknown_type);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
    }

    pub unsafe fn Generate_ElementsTransitionAndStore(this: *mut Self, mut store_mode: KeyedAccessStoreMode) {
        let receiver = CodeAssembler::Parameter_JSObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab3fd.p() }),
        );
        let key = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b853e.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d707.p() }),
        );
        let map = CodeAssembler::Parameter_Map(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kMap,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3142e.p() }),
        );
        let slot = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_013b2.p() }),
        );
        let vector = CodeAssembler::Parameter_FeedbackVector(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97b28.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreTransitionDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e02b0.p() }),
        );
        CodeAssembler::Comment_KeyedAccessStoreMode_ref(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"ElementsTransitionAndStore: store_mode=".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7617c.p() }),
            ),
            &raw mut store_mode,
        );
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        if FlagValues::trace_elements_transitions.to_bool() {
            // Tracing elements transitions is the job of the runtime.
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, miss);
        } else {
            // TODO(v8:8481): Pass from_kind and to_kind in feedback vector slots.
            {
                rt::temp!(t_1, __Cr_function_fn_9aa36);
                Self::DispatchForElementsKindTransition(
                    this,
                    CodeStubAssembler::LoadElementsKind(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::new_T::<JSObject>(receiver),
                    ),
                    CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, map),
                    {
                        __Cr_function_fn_9aa36::__Cr_ctor_Lambda_void_Lambda_647_46b89(
                            t_1.p(),
                            HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda {
                                this_: this,
                                miss,
                                receiver,
                                map,
                                key,
                                value,
                                store_mode,
                                context,
                            },
                        );
                        t_1.live()
                    },
                );
            }
            CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, value);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_fa25f::<
            JSObject,
            Map,
            Smi,
            FeedbackVector,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kElementsTransitionAndStoreIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
            value,
            map,
            slot,
            vector,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda {
    pub this_: *mut HandlerBuiltinsAssembler,
    pub miss: *mut CodeAssemblerLabel,
    pub receiver: TNode<JSObject>,
    pub map: TNode<Map>,
    pub key: TNode<Object>,
    pub value: TNode<Object>,
    pub store_mode: KeyedAccessStoreMode,
    pub context: TNode<Context>,
}

impl HandlerBuiltinsAssembler_Generate_ElementsTransitionAndStore_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, from_kind: ElementsKind, to_kind: ElementsKind) {
        CodeStubAssembler::TransitionElementsKind(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).receiver,
            (*this).map,
            from_kind,
            to_kind,
            (*this).miss,
        );
        CodeStubAssembler::EmitElementStore(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).receiver,
            (*this).key,
            (*this).value,
            to_kind,
            (*this).store_mode,
            (*this).miss,
            (*this).context,
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_InBounds(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ElementsTransitionAndStore_InBoundsAssembler);
        ElementsTransitionAndStore_InBoundsAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ElementsTransitionAndStore_InBounds".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            178,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_InBounds,
        );
        ElementsTransitionAndStore_InBoundsAssembler::GenerateElementsTransitionAndStore_InBoundsImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStore_InBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for ElementsTransitionAndStore_InBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStore_InBoundsAssembler) {
        ElementsTransitionAndStore_InBoundsAssembler::dtor(this)
    }
}

impl ElementsTransitionAndStore_InBoundsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateElementsTransitionAndStore_InBoundsImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_ElementsTransitionAndStore(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kInBounds,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler);
        ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            183,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW,
        );
        ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler::GenerateElementsTransitionAndStore_NoTransitionGrowAndHandleCOWImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler) {
        ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler::dtor(this)
    }
}

impl ElementsTransitionAndStore_NoTransitionGrowAndHandleCOWAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateElementsTransitionAndStore_NoTransitionGrowAndHandleCOWImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_ElementsTransitionAndStore(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kGrowAndHandleCOW,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler);
        ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            188,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB,
        );
        ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler::GenerateElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler) {
        ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler::dtor(this)
    }
}

impl ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOBImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_ElementsTransitionAndStore(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kIgnoreTypedArrayOOB,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ElementsTransitionAndStore_NoTransitionHandleCOWAssembler);
        ElementsTransitionAndStore_NoTransitionHandleCOWAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ElementsTransitionAndStore_NoTransitionHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            194,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_NoTransitionHandleCOW,
        );
        ElementsTransitionAndStore_NoTransitionHandleCOWAssembler::GenerateElementsTransitionAndStore_NoTransitionHandleCOWImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStore_NoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for ElementsTransitionAndStore_NoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStore_NoTransitionHandleCOWAssembler) {
        ElementsTransitionAndStore_NoTransitionHandleCOWAssembler::dtor(this)
    }
}

impl ElementsTransitionAndStore_NoTransitionHandleCOWAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateElementsTransitionAndStore_NoTransitionHandleCOWImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_ElementsTransitionAndStore(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kHandleCOW,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn DispatchByElementsKind(
        this: *mut Self,
        elements_kind: TNode<Int32T>,
        case_function: *const __Cr_function_703b7<*const __policy_storage, ElementsKind>,
        handle_typed_elements_kind: bool,
    ) {
        rt::local!(next, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _next = rt::guard(next);
        rt::local!(if_unknown_type, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_unknown_type,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_unknown_type = rt::guard(if_unknown_type);
        let mut elements_kinds: [i32; 34] = [
            PACKED_SMI_ELEMENTS as i32,
            HOLEY_SMI_ELEMENTS as i32,
            PACKED_ELEMENTS as i32,
            PACKED_NONEXTENSIBLE_ELEMENTS as i32,
            PACKED_SEALED_ELEMENTS as i32,
            HOLEY_ELEMENTS as i32,
            HOLEY_NONEXTENSIBLE_ELEMENTS as i32,
            HOLEY_SEALED_ELEMENTS as i32,
            PACKED_DOUBLE_ELEMENTS as i32,
            HOLEY_DOUBLE_ELEMENTS as i32,
            UINT8_ELEMENTS as i32,
            INT8_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            FLOAT16_ELEMENTS as i32,
            FLOAT32_ELEMENTS as i32,
            FLOAT64_ELEMENTS as i32,
            UINT8_CLAMPED_ELEMENTS as i32,
            BIGUINT64_ELEMENTS as i32,
            BIGINT64_ELEMENTS as i32,
            RAB_GSAB_UINT8_ELEMENTS as i32,
            RAB_GSAB_INT8_ELEMENTS as i32,
            RAB_GSAB_UINT16_ELEMENTS as i32,
            RAB_GSAB_INT16_ELEMENTS as i32,
            RAB_GSAB_UINT32_ELEMENTS as i32,
            RAB_GSAB_INT32_ELEMENTS as i32,
            RAB_GSAB_FLOAT16_ELEMENTS as i32,
            RAB_GSAB_FLOAT32_ELEMENTS as i32,
            RAB_GSAB_FLOAT64_ELEMENTS as i32,
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
            RAB_GSAB_BIGUINT64_ELEMENTS as i32,
            RAB_GSAB_BIGINT64_ELEMENTS as i32,
        ];
        rt::local!(if_PACKED_SMI_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SMI_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SMI_ELEMENTS = rt::guard(if_PACKED_SMI_ELEMENTS);
        rt::local!(if_HOLEY_SMI_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_SMI_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_SMI_ELEMENTS = rt::guard(if_HOLEY_SMI_ELEMENTS);
        rt::local!(if_PACKED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_ELEMENTS = rt::guard(if_PACKED_ELEMENTS);
        rt::local!(if_PACKED_NONEXTENSIBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_NONEXTENSIBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_NONEXTENSIBLE_ELEMENTS = rt::guard(if_PACKED_NONEXTENSIBLE_ELEMENTS);
        rt::local!(if_PACKED_SEALED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_SEALED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_SEALED_ELEMENTS = rt::guard(if_PACKED_SEALED_ELEMENTS);
        rt::local!(if_HOLEY_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_ELEMENTS = rt::guard(if_HOLEY_ELEMENTS);
        rt::local!(if_HOLEY_NONEXTENSIBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_NONEXTENSIBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_NONEXTENSIBLE_ELEMENTS = rt::guard(if_HOLEY_NONEXTENSIBLE_ELEMENTS);
        rt::local!(if_HOLEY_SEALED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_SEALED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_SEALED_ELEMENTS = rt::guard(if_HOLEY_SEALED_ELEMENTS);
        rt::local!(if_PACKED_DOUBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_PACKED_DOUBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_PACKED_DOUBLE_ELEMENTS = rt::guard(if_PACKED_DOUBLE_ELEMENTS);
        rt::local!(if_HOLEY_DOUBLE_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_HOLEY_DOUBLE_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_HOLEY_DOUBLE_ELEMENTS = rt::guard(if_HOLEY_DOUBLE_ELEMENTS);
        rt::local!(if_UINT8_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_UINT8_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_UINT8_ELEMENTS = rt::guard(if_UINT8_ELEMENTS);
        rt::local!(if_INT8_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_INT8_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_INT8_ELEMENTS = rt::guard(if_INT8_ELEMENTS);
        rt::local!(if_UINT16_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_UINT16_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_UINT16_ELEMENTS = rt::guard(if_UINT16_ELEMENTS);
        rt::local!(if_INT16_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_INT16_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_INT16_ELEMENTS = rt::guard(if_INT16_ELEMENTS);
        rt::local!(if_UINT32_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_UINT32_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_UINT32_ELEMENTS = rt::guard(if_UINT32_ELEMENTS);
        rt::local!(if_INT32_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_INT32_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_INT32_ELEMENTS = rt::guard(if_INT32_ELEMENTS);
        rt::local!(if_FLOAT16_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_FLOAT16_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_FLOAT16_ELEMENTS = rt::guard(if_FLOAT16_ELEMENTS);
        rt::local!(if_FLOAT32_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_FLOAT32_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_FLOAT32_ELEMENTS = rt::guard(if_FLOAT32_ELEMENTS);
        rt::local!(if_FLOAT64_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_FLOAT64_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_FLOAT64_ELEMENTS = rt::guard(if_FLOAT64_ELEMENTS);
        rt::local!(if_UINT8_CLAMPED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_UINT8_CLAMPED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_UINT8_CLAMPED_ELEMENTS = rt::guard(if_UINT8_CLAMPED_ELEMENTS);
        rt::local!(if_BIGUINT64_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_BIGUINT64_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_BIGUINT64_ELEMENTS = rt::guard(if_BIGUINT64_ELEMENTS);
        rt::local!(if_BIGINT64_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_BIGINT64_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_BIGINT64_ELEMENTS = rt::guard(if_BIGINT64_ELEMENTS);
        rt::local!(if_RAB_GSAB_UINT8_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_UINT8_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_UINT8_ELEMENTS = rt::guard(if_RAB_GSAB_UINT8_ELEMENTS);
        rt::local!(if_RAB_GSAB_INT8_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_INT8_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_INT8_ELEMENTS = rt::guard(if_RAB_GSAB_INT8_ELEMENTS);
        rt::local!(if_RAB_GSAB_UINT16_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_UINT16_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_UINT16_ELEMENTS = rt::guard(if_RAB_GSAB_UINT16_ELEMENTS);
        rt::local!(if_RAB_GSAB_INT16_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_INT16_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_INT16_ELEMENTS = rt::guard(if_RAB_GSAB_INT16_ELEMENTS);
        rt::local!(if_RAB_GSAB_UINT32_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_UINT32_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_UINT32_ELEMENTS = rt::guard(if_RAB_GSAB_UINT32_ELEMENTS);
        rt::local!(if_RAB_GSAB_INT32_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_INT32_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_INT32_ELEMENTS = rt::guard(if_RAB_GSAB_INT32_ELEMENTS);
        rt::local!(if_RAB_GSAB_FLOAT16_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_FLOAT16_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_FLOAT16_ELEMENTS = rt::guard(if_RAB_GSAB_FLOAT16_ELEMENTS);
        rt::local!(if_RAB_GSAB_FLOAT32_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_FLOAT32_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_FLOAT32_ELEMENTS = rt::guard(if_RAB_GSAB_FLOAT32_ELEMENTS);
        rt::local!(if_RAB_GSAB_FLOAT64_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_FLOAT64_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_FLOAT64_ELEMENTS = rt::guard(if_RAB_GSAB_FLOAT64_ELEMENTS);
        rt::local!(if_RAB_GSAB_UINT8_CLAMPED_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_UINT8_CLAMPED_ELEMENTS = rt::guard(if_RAB_GSAB_UINT8_CLAMPED_ELEMENTS);
        rt::local!(if_RAB_GSAB_BIGUINT64_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_BIGUINT64_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_BIGUINT64_ELEMENTS = rt::guard(if_RAB_GSAB_BIGUINT64_ELEMENTS);
        rt::local!(if_RAB_GSAB_BIGINT64_ELEMENTS, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_RAB_GSAB_BIGINT64_ELEMENTS,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_RAB_GSAB_BIGINT64_ELEMENTS = rt::guard(if_RAB_GSAB_BIGINT64_ELEMENTS);
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 34] = [
            if_PACKED_SMI_ELEMENTS,
            if_HOLEY_SMI_ELEMENTS,
            if_PACKED_ELEMENTS,
            if_PACKED_NONEXTENSIBLE_ELEMENTS,
            if_PACKED_SEALED_ELEMENTS,
            if_HOLEY_ELEMENTS,
            if_HOLEY_NONEXTENSIBLE_ELEMENTS,
            if_HOLEY_SEALED_ELEMENTS,
            if_PACKED_DOUBLE_ELEMENTS,
            if_HOLEY_DOUBLE_ELEMENTS,
            if_UINT8_ELEMENTS,
            if_INT8_ELEMENTS,
            if_UINT16_ELEMENTS,
            if_INT16_ELEMENTS,
            if_UINT32_ELEMENTS,
            if_INT32_ELEMENTS,
            if_FLOAT16_ELEMENTS,
            if_FLOAT32_ELEMENTS,
            if_FLOAT64_ELEMENTS,
            if_UINT8_CLAMPED_ELEMENTS,
            if_BIGUINT64_ELEMENTS,
            if_BIGINT64_ELEMENTS,
            if_RAB_GSAB_UINT8_ELEMENTS,
            if_RAB_GSAB_INT8_ELEMENTS,
            if_RAB_GSAB_UINT16_ELEMENTS,
            if_RAB_GSAB_INT16_ELEMENTS,
            if_RAB_GSAB_UINT32_ELEMENTS,
            if_RAB_GSAB_INT32_ELEMENTS,
            if_RAB_GSAB_FLOAT16_ELEMENTS,
            if_RAB_GSAB_FLOAT32_ELEMENTS,
            if_RAB_GSAB_FLOAT64_ELEMENTS,
            if_RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            if_RAB_GSAB_BIGUINT64_ELEMENTS,
            if_RAB_GSAB_BIGINT64_ELEMENTS,
        ];
        // TODO(mythria): Do not emit cases for typed elements kind when
        // handle_typed_elements is false to decrease the size of the jump table.
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            if_unknown_type,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const elements_kinds),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SMI_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(PACKED_SMI_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                PACKED_SMI_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_SMI_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(HOLEY_SMI_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                HOLEY_SMI_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(PACKED_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                PACKED_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_NONEXTENSIBLE_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(PACKED_NONEXTENSIBLE_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                PACKED_NONEXTENSIBLE_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_SEALED_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(PACKED_SEALED_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                PACKED_SEALED_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(HOLEY_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                HOLEY_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_NONEXTENSIBLE_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(HOLEY_NONEXTENSIBLE_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                HOLEY_NONEXTENSIBLE_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_SEALED_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(HOLEY_SEALED_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                HOLEY_SEALED_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_PACKED_DOUBLE_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(PACKED_DOUBLE_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                PACKED_DOUBLE_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_HOLEY_DOUBLE_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(HOLEY_DOUBLE_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                HOLEY_DOUBLE_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_UINT8_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(UINT8_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                UINT8_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_INT8_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(INT8_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                INT8_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_UINT16_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(UINT16_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                UINT16_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_INT16_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(INT16_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                INT16_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_UINT32_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(UINT32_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                UINT32_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_INT32_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(INT32_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                INT32_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_FLOAT16_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(FLOAT16_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                FLOAT16_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_FLOAT32_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(FLOAT32_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                FLOAT32_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_FLOAT64_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(FLOAT64_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                FLOAT64_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_UINT8_CLAMPED_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(UINT8_CLAMPED_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                UINT8_CLAMPED_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_BIGUINT64_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(BIGUINT64_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                BIGUINT64_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_BIGINT64_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(BIGINT64_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                BIGINT64_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_UINT8_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_UINT8_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_UINT8_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_INT8_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_INT8_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_INT8_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_UINT16_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_UINT16_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_UINT16_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_INT16_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_INT16_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_INT16_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_UINT32_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_UINT32_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_UINT32_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_INT32_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_INT32_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_INT32_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_FLOAT16_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_FLOAT16_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_FLOAT16_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_FLOAT32_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_FLOAT32_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_FLOAT32_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_FLOAT64_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_FLOAT64_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_FLOAT64_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_UINT8_CLAMPED_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_UINT8_CLAMPED_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_BIGUINT64_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_BIGUINT64_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_BIGUINT64_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_RAB_GSAB_BIGINT64_ELEMENTS);
        if !handle_typed_elements_kind && IsTypedArrayOrRabGsabTypedArrayElementsKind(RAB_GSAB_BIGINT64_ELEMENTS) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        } else {
            __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_call_T_const_fdabb(
                case_function,
                RAB_GSAB_BIGINT64_ELEMENTS,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_unknown_type);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
    }

    pub unsafe fn Generate_StoreFastElementIC(this: *mut Self, mut store_mode: KeyedAccessStoreMode) {
        let receiver = CodeAssembler::Parameter_JSObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9b31d.p() }),
        );
        let key = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60b4f.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_49d01.p() }),
        );
        let slot = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8662.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_183f2.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27923.p() }),
        );
        CodeAssembler::Comment_KeyedAccessStoreMode_ref(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreFastElementStub: store_mode=".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a536c.p() }),
            ),
            &raw mut store_mode,
        );
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        // For typed arrays maybe_converted_value contains the value obtained after
        // calling ToNumber. We should pass the converted value to the runtime to
        // avoid doing the user visible conversion again.
        rt::local!(maybe_converted_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            maybe_converted_value,
            value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _maybe_converted_value = rt::guard(maybe_converted_value);
        // TODO(v8:8481): Pass elements_kind in feedback vector slots.
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, ElementsKind>);
            Self::DispatchByElementsKind(
                this,
                CodeStubAssembler::LoadElementsKind(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSObject>(receiver),
                ),
                {
                    __Cr_function_703b7::<*const __policy_storage, ElementsKind>::__Cr_ctor_Lambda_void_Lambda_647_8c4b8(t_1.p(), HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda { this_: this, miss, maybe_converted_value, receiver, key, value, store_mode, context });
                    t_1.live()
                },
                StoreModeSupportsTypeArray(store_mode),
            );
        }
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<Smi, HeapObject, JSObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedStoreIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(maybe_converted_value),
            slot,
            vector,
            receiver,
            key,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda {
    pub this_: *mut HandlerBuiltinsAssembler,
    pub miss: *mut CodeAssemblerLabel,
    pub maybe_converted_value: *mut TypedCodeAssemblerVariable<Object>,
    pub receiver: TNode<JSObject>,
    pub key: TNode<Object>,
    pub value: TNode<Object>,
    pub store_mode: KeyedAccessStoreMode,
    pub context: TNode<Context>,
}

impl HandlerBuiltinsAssembler_Generate_StoreFastElementIC_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, elements_kind: ElementsKind) {
        CodeStubAssembler::EmitElementStore(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).receiver,
            (*this).key,
            (*this).value,
            elements_kind,
            (*this).store_mode,
            (*this).miss,
            (*this).context,
            (*this).maybe_converted_value,
        );
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_InBounds(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StoreFastElementIC_InBoundsAssembler);
        StoreFastElementIC_InBoundsAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StoreFastElementIC_InBounds".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            336,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StoreFastElementIC_InBounds);
        StoreFastElementIC_InBoundsAssembler::GenerateStoreFastElementIC_InBoundsImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementIC_InBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for StoreFastElementIC_InBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementIC_InBoundsAssembler) {
        StoreFastElementIC_InBoundsAssembler::dtor(this)
    }
}

impl StoreFastElementIC_InBoundsAssembler {
    pub unsafe fn GenerateStoreFastElementIC_InBoundsImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_StoreFastElementIC(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kInBounds,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler);
        StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StoreFastElementIC_NoTransitionGrowAndHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            343,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW,
        );
        StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler::GenerateStoreFastElementIC_NoTransitionGrowAndHandleCOWImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler) {
        StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler::dtor(this)
    }
}

impl StoreFastElementIC_NoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn GenerateStoreFastElementIC_NoTransitionGrowAndHandleCOWImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_StoreFastElementIC(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kGrowAndHandleCOW,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler);
        StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            348,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB,
        );
        StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler::GenerateStoreFastElementIC_NoTransitionIgnoreTypedArrayOOBImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler) {
        StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler::dtor(this)
    }
}

impl StoreFastElementIC_NoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn GenerateStoreFastElementIC_NoTransitionIgnoreTypedArrayOOBImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_StoreFastElementIC(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kIgnoreTypedArrayOOB,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StoreFastElementIC_NoTransitionHandleCOWAssembler);
        StoreFastElementIC_NoTransitionHandleCOWAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StoreFastElementIC_NoTransitionHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            352,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::StoreFastElementIC_NoTransitionHandleCOW,
        );
        StoreFastElementIC_NoTransitionHandleCOWAssembler::GenerateStoreFastElementIC_NoTransitionHandleCOWImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementIC_NoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for StoreFastElementIC_NoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementIC_NoTransitionHandleCOWAssembler) {
        StoreFastElementIC_NoTransitionHandleCOWAssembler::dtor(this)
    }
}

impl StoreFastElementIC_NoTransitionHandleCOWAssembler {
    pub unsafe fn GenerateStoreFastElementIC_NoTransitionHandleCOWImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_StoreFastElementIC(
            this as *mut HandlerBuiltinsAssembler,
            keyed_access_store_mode::kHandleCOW,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn LoadIC_FunctionPrototype(state: *mut CodeAssemblerState) {
        rt::local!(assembler, LoadIC_FunctionPrototypeAssembler);
        LoadIC_FunctionPrototypeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LoadIC_FunctionPrototype".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            356,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::LoadIC_FunctionPrototype);
        LoadIC_FunctionPrototypeAssembler::GenerateLoadIC_FunctionPrototypeImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIC_FunctionPrototypeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LoadIC_FunctionPrototypeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIC_FunctionPrototypeAssembler) { LoadIC_FunctionPrototypeAssembler::dtor(this) }
}

impl LoadIC_FunctionPrototypeAssembler {
    pub unsafe fn GenerateLoadIC_FunctionPrototypeImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSFunction(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c50e2.p() }),
        );
        let name = Self::Parameter_Name(
            this,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_261c7.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0bbea.p() }),
        );
        let vector = Self::Parameter_FeedbackVector(
            this,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a648c.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a51e6.p() }),
        );
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::LoadJSFunctionPrototype(
                this as *mut CodeStubAssembler,
                receiver,
                miss,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<TypedCodeAssemblerVariable<JSAny>>(),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_T_T_T_1417::<JSFunction, Name, Smi, FeedbackVector>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSFunction> {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Name(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Name> {
        CodeAssembler::Parameter_Name(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn StoreGlobalIC_Slow(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StoreGlobalIC_SlowAssembler);
        StoreGlobalIC_SlowAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StoreGlobalIC_Slow".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            370,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::StoreGlobalIC_Slow);
        StoreGlobalIC_SlowAssembler::GenerateStoreGlobalIC_SlowImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalIC_SlowAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StoreGlobalIC_SlowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreGlobalIC_SlowAssembler) { StoreGlobalIC_SlowAssembler::dtor(this) }
}

impl StoreGlobalIC_SlowAssembler {
    pub unsafe fn GenerateStoreGlobalIC_SlowImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4c9c1.p() }),
        );
        let name = Self::Parameter_Name(
            this,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_da926.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42b64.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_568ec.p() }),
        );
        let vector = Self::Parameter_FeedbackVector(
            this,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_652de.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e855.p() }),
        );
        // The slow case calls into the runtime to complete the store without causing
        // an IC miss that would otherwise cause a transition to the generic stub.
        CodeAssembler::TailCallRuntime_TNode_Object_1983(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kStoreGlobalIC_Slow,
            TNode::<Object>::new_T::<Context>(context),
            value,
            slot,
            vector,
            receiver,
            name,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: StoreWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: StoreWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Name(
        this: *mut Self,
        index: StoreWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Name> {
        CodeAssembler::Parameter_Name(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: StoreWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: StoreWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn KeyedLoadIC_SloppyArguments(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedLoadIC_SloppyArgumentsAssembler);
        KeyedLoadIC_SloppyArgumentsAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"KeyedLoadIC_SloppyArguments".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            384,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::KeyedLoadIC_SloppyArguments);
        KeyedLoadIC_SloppyArgumentsAssembler::GenerateKeyedLoadIC_SloppyArgumentsImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadIC_SloppyArgumentsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for KeyedLoadIC_SloppyArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedLoadIC_SloppyArgumentsAssembler) {
        KeyedLoadIC_SloppyArgumentsAssembler::dtor(this)
    }
}

impl KeyedLoadIC_SloppyArgumentsAssembler {
    pub unsafe fn GenerateKeyedLoadIC_SloppyArgumentsImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSObject(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c2c3.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_48f31.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01216.p() }),
        );
        let vector = Self::Parameter_HeapObject(
            this,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_61d2c.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6eda0.p() }),
        );
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        let result = TNode::<Object>::new_T::<JSAny>(TorqueGeneratedExportedMacrosAssembler::SloppyArgumentsLoad(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            key,
            miss,
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09f36.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kKeyedLoadIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSObject> {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn Generate_KeyedStoreIC_SloppyArguments(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_08f3a.p() }),
        );
        let key = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2d57a.p() }),
        );
        let value = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c603e.p() }),
        );
        let slot = CodeAssembler::Parameter_Smi(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a12b4.p() }),
        );
        let vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0ab52.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e9162.p() }),
        );
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        TorqueGeneratedExportedMacrosAssembler::SloppyArgumentsStore(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            key,
            value,
            miss,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(value),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
        CodeAssembler::TailCallRuntime_TNode_JSAny_85ba(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedStoreIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            value,
            slot,
            vector,
            receiver,
            key,
        );
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_InBounds(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreIC_SloppyArguments_InBoundsAssembler);
        KeyedStoreIC_SloppyArguments_InBoundsAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"KeyedStoreIC_SloppyArguments_InBounds".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            423,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_InBounds,
        );
        KeyedStoreIC_SloppyArguments_InBoundsAssembler::GenerateKeyedStoreIC_SloppyArguments_InBoundsImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC_SloppyArguments_InBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for KeyedStoreIC_SloppyArguments_InBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreIC_SloppyArguments_InBoundsAssembler) {
        KeyedStoreIC_SloppyArguments_InBoundsAssembler::dtor(this)
    }
}

impl KeyedStoreIC_SloppyArguments_InBoundsAssembler {
    pub unsafe fn GenerateKeyedStoreIC_SloppyArguments_InBoundsImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_KeyedStoreIC_SloppyArguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler);
        KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            428,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW,
        );
        KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler::GenerateKeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler) {
        KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler::dtor(this)
    }
}

impl KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn GenerateKeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOWImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_KeyedStoreIC_SloppyArguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler);
        KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB,
        );
        KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler::GenerateKeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler) {
        KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler::dtor(this)
    }
}

impl KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn GenerateKeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOBImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_KeyedStoreIC_SloppyArguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler);
        KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            438,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW,
        );
        KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler::GenerateKeyedStoreIC_SloppyArguments_NoTransitionHandleCOWImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler) {
        KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler::dtor(this)
    }
}

impl KeyedStoreIC_SloppyArguments_NoTransitionHandleCOWAssembler {
    pub unsafe fn GenerateKeyedStoreIC_SloppyArguments_NoTransitionHandleCOWImpl(this: *mut Self) {
        HandlerBuiltinsAssembler::Generate_KeyedStoreIC_SloppyArguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn LoadIndexedInterceptorIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, LoadIndexedInterceptorICAssembler);
        LoadIndexedInterceptorICAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LoadIndexedInterceptorIC".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            442,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::LoadIndexedInterceptorIC);
        LoadIndexedInterceptorICAssembler::GenerateLoadIndexedInterceptorICImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIndexedInterceptorICAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LoadIndexedInterceptorICAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIndexedInterceptorICAssembler) { LoadIndexedInterceptorICAssembler::dtor(this) }
}

impl LoadIndexedInterceptorICAssembler {
    pub unsafe fn GenerateLoadIndexedInterceptorICImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSObject(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_485cd.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8b9a7.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d870c.p() }),
        );
        let vector = Self::Parameter_HeapObject(
            this,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_510f8.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be1cd.p() }),
        );
        rt::local!(if_keyispositivesmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_keyispositivesmi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyispositivesmi = rt::guard(if_keyispositivesmi);
        rt::local!(if_keyisinvalid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_keyisinvalid,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyisinvalid = rt::guard(if_keyisinvalid);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsPositiveSmi(
                this as *mut CodeStubAssembler,
                key,
            )),
            if_keyispositivesmi,
            if_keyisinvalid,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_keyispositivesmi);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_1417::<JSObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kLoadElementWithInterceptor,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_keyisinvalid);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedLoadIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSObject> {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn KeyedHasIC_SloppyArguments(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedHasIC_SloppyArgumentsAssembler);
        KeyedHasIC_SloppyArgumentsAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"KeyedHasIC_SloppyArguments".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            459,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::KeyedHasIC_SloppyArguments);
        KeyedHasIC_SloppyArgumentsAssembler::GenerateKeyedHasIC_SloppyArgumentsImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedHasIC_SloppyArgumentsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl rt::Destroy for KeyedHasIC_SloppyArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedHasIC_SloppyArgumentsAssembler) {
        KeyedHasIC_SloppyArgumentsAssembler::dtor(this)
    }
}

impl KeyedHasIC_SloppyArgumentsAssembler {
    pub unsafe fn GenerateKeyedHasIC_SloppyArgumentsImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSObject(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ac1c2.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d7e6.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39902.p() }),
        );
        let vector = Self::Parameter_HeapObject(
            this,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a20f0.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ad4c2.p() }),
        );
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        let result = TNode::<Object>::new_T::<JSAny>(TorqueGeneratedExportedMacrosAssembler::SloppyArgumentsHas(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            receiver,
            key,
            miss,
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, miss);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Miss".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_221e8.p() }),
            ),
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kKeyedHasIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::ctor(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSObject> {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandlerBuiltinsAssembler::dtor(this as *mut HandlerBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn HasIndexedInterceptorIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, HasIndexedInterceptorICAssembler);
        HasIndexedInterceptorICAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"HasIndexedInterceptorIC".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            479,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::HasIndexedInterceptorIC);
        HasIndexedInterceptorICAssembler::GenerateHasIndexedInterceptorICImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasIndexedInterceptorICAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for HasIndexedInterceptorICAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasIndexedInterceptorICAssembler) { HasIndexedInterceptorICAssembler::dtor(this) }
}

impl HasIndexedInterceptorICAssembler {
    pub unsafe fn GenerateHasIndexedInterceptorICImpl(this: *mut Self) {
        let receiver = Self::Parameter_JSObject(
            this,
            LoadWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c9e60.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            LoadWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e7f62.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            LoadWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5e10.p() }),
        );
        let vector = Self::Parameter_HeapObject(
            this,
            LoadWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fda2f.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            LoadWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bfc9c.p() }),
        );
        rt::local!(if_keyispositivesmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_keyispositivesmi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyispositivesmi = rt::guard(if_keyispositivesmi);
        rt::local!(if_keyisinvalid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_keyisinvalid,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyisinvalid = rt::guard(if_keyisinvalid);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsPositiveSmi(
                this as *mut CodeStubAssembler,
                key,
            )),
            if_keyispositivesmi,
            if_keyisinvalid,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_keyispositivesmi);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_1417::<JSObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kHasElementWithInterceptor,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_keyisinvalid);
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kKeyedHasIC_Miss,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSObject> {
        CodeAssembler::Parameter_JSObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: LoadWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}
