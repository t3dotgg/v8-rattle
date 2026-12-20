// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-global-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_GlobalIsFinite_InterfaceDescriptor, Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices,
    Builtin_GlobalIsNaN_InterfaceDescriptor, Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0957c, __Cr_source_location___impl_value_222ed,
    __Cr_source_location___impl_value_3d646, __Cr_source_location___impl_value_76191,
};
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_1;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{TNode_Context, TNode_IntegralT, TNode_MaybeObject, TNode_Object};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, TypedCodeAssemblerVariable_Object,
};

impl Generate {
    pub unsafe fn GlobalIsFinite(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GlobalIsFiniteAssembler);
        GlobalIsFiniteAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GlobalIsFinite".as_ptr(),
            c"../../src/builtins/builtins-global-gen.cc".as_ptr(),
            15,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GlobalIsFinite);
        GlobalIsFiniteAssembler::GenerateGlobalIsFiniteImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalIsFiniteAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GlobalIsFiniteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalIsFiniteAssembler) { GlobalIsFiniteAssembler::dtor(this) }
}

impl GlobalIsFiniteAssembler {
    pub unsafe fn GenerateGlobalIsFiniteImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_GlobalIsFinite_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_222ed.p() }),
        );
        let mut return_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(&raw mut return_true);
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(&raw mut return_false);
        let mut var_num = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_num, &raw mut (*this).base.base_CodeAssembler);
        let _var_num = rt::guard(&raw mut var_num);
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_num as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_num,
            Self::Parameter_Object(
                this,
                Builtin_GlobalIsFinite_InterfaceDescriptor::kNumber,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76191.p() }),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        {
            let num = TypedCodeAssemblerVariable_Object::value(&raw const var_num);
            // Check if {num} is a Smi or a HeapObject.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(num),
                )),
                &raw mut return_true,
                goto_hint::kNone,
            );
            let num_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, num, rt::EMPTY.as_ptr()),
            );
            // Check if {num_heap_object} is a HeapNumber.
            let mut if_numisheapnumber = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_numisheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_numisheapnumber = rt::guard(&raw mut if_numisheapnumber);
            let mut if_numisnotheapnumber = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_numisnotheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_numisnotheapnumber = rt::guard(&raw mut if_numisnotheapnumber);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    num_heap_object,
                )),
                &raw mut if_numisheapnumber,
                &raw mut if_numisnotheapnumber,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_numisheapnumber);
            // Check if {num_heap_object} contains a finite, non-NaN value.
            let num_value = CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, num_heap_object);
            CodeStubAssembler::BranchIfFloat64IsNaN(
                this as *mut CodeStubAssembler,
                CodeAssembler::Float64Sub(&raw mut (*this).base.base_CodeAssembler, num_value, num_value),
                &raw mut return_false,
                &raw mut return_true,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_num,
                CodeAssembler::CallBuiltin_Object_TNode_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::NonNumberToNumber,
                    TNode_Object::new_Context(context),
                    num_heap_object,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GlobalIsNaN(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GlobalIsNaNAssembler);
        GlobalIsNaNAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GlobalIsNaN".as_ptr(),
            c"../../src/builtins/builtins-global-gen.cc".as_ptr(),
            64,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GlobalIsNaN);
        GlobalIsNaNAssembler::GenerateGlobalIsNaNImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalIsNaNAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GlobalIsNaNAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalIsNaNAssembler) { GlobalIsNaNAssembler::dtor(this) }
}

impl GlobalIsNaNAssembler {
    pub unsafe fn GenerateGlobalIsNaNImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_GlobalIsNaN_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0957c.p() }),
        );
        let mut return_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(&raw mut return_true);
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(&raw mut return_false);
        let mut var_num = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_num, &raw mut (*this).base.base_CodeAssembler);
        let _var_num = rt::guard(&raw mut var_num);
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_num as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_num,
            Self::Parameter_Object(
                this,
                Builtin_GlobalIsNaN_InterfaceDescriptor::kNumber,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d646.p() }),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        {
            let num = TypedCodeAssemblerVariable_Object::value(&raw const var_num);
            // Check if {num} is a Smi or a HeapObject.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(num),
                )),
                &raw mut return_false,
                goto_hint::kNone,
            );
            let num_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, num, rt::EMPTY.as_ptr()),
            );
            // Check if {num_heap_object} is a HeapNumber.
            let mut if_numisheapnumber = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_numisheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_numisheapnumber = rt::guard(&raw mut if_numisheapnumber);
            let mut if_numisnotheapnumber = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_numisnotheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_numisnotheapnumber = rt::guard(&raw mut if_numisnotheapnumber);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    num_heap_object,
                )),
                &raw mut if_numisheapnumber,
                &raw mut if_numisnotheapnumber,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_numisheapnumber);
            // Check if {num_heap_object} contains a NaN.
            let num_value = CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, num_heap_object);
            CodeStubAssembler::BranchIfFloat64IsNaN(
                this as *mut CodeStubAssembler,
                num_value,
                &raw mut return_true,
                &raw mut return_false,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_num,
                CodeAssembler::CallBuiltin_Object_TNode_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::NonNumberToNumber,
                    TNode_Object::new_Context(context),
                    num_heap_object,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}
