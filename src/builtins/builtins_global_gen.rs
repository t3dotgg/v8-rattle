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
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, IntegralT, PhiMachineRepresentationOf_Object, TNode};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, True};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::MaybeObject;

impl Generate {
    /// https://tc39.es/ecma262/#sec-isfinite-number
    pub unsafe fn GlobalIsFinite(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-isfinite-number
        rt::local!(assembler, GlobalIsFiniteAssembler);
        GlobalIsFiniteAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GlobalIsFinite".as_ptr(),
            c"../../src/builtins/builtins-global-gen.cc".as_ptr(),
            15,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::GlobalIsFinite);
        GlobalIsFiniteAssembler::GenerateGlobalIsFiniteImpl(assembler);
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
        rt::local!(return_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(return_true);
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(return_false);
        // We might need to loop once for ToNumber conversion.
        rt::local!(var_num, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_num,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_num = rt::guard(var_num);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base_CodeAssembler,
            var_num as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_num,
            Self::Parameter_Object(
                this,
                Builtin_GlobalIsFinite_InterfaceDescriptor::kNumber,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76191.p() }),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        {
            let num = TypedCodeAssemblerVariable::<Object>::value(var_num);
            // Check if {num} is a Smi or a HeapObject.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(num),
                )),
                return_true,
                goto_hint::kNone,
            );
            let num_heap_object = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                &mut CodeAssembler::Cast_T::<Object>(&raw mut (*this).base.base_CodeAssembler, num, rt::EMPTY.as_ptr()),
            );
            // Check if {num_heap_object} is a HeapNumber.
            rt::local!(if_numisheapnumber, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_numisheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_numisheapnumber = rt::guard(if_numisheapnumber);
            rt::local!(if_numisnotheapnumber, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_numisnotheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_numisnotheapnumber = rt::guard(if_numisnotheapnumber);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    num_heap_object,
                )),
                if_numisheapnumber,
                if_numisnotheapnumber,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_numisheapnumber);
            // Check if {num_heap_object} contains a finite, non-NaN value.
            let num_value = CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, num_heap_object);
            CodeStubAssembler::BranchIfFloat64IsNaN(
                this as *mut CodeStubAssembler,
                CodeAssembler::Float64Sub(&raw mut (*this).base.base_CodeAssembler, num_value, num_value),
                return_false,
                return_true,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_num,
                CodeAssembler::CallBuiltin::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::NonNumberToNumber,
                    TNode::<Object>::new_T::<Context>(context),
                    num_heap_object,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-isfinite-number
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-isfinite-number
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-isfinite-number
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-isnan-number
    pub unsafe fn GlobalIsNaN(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-isnan-number
        rt::local!(assembler, GlobalIsNaNAssembler);
        GlobalIsNaNAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GlobalIsNaN".as_ptr(),
            c"../../src/builtins/builtins-global-gen.cc".as_ptr(),
            64,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::GlobalIsNaN);
        GlobalIsNaNAssembler::GenerateGlobalIsNaNImpl(assembler);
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
        rt::local!(return_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(return_true);
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(return_false);
        // We might need to loop once for ToNumber conversion.
        rt::local!(var_num, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_num,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_num = rt::guard(var_num);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base_CodeAssembler,
            var_num as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_num,
            Self::Parameter_Object(
                this,
                Builtin_GlobalIsNaN_InterfaceDescriptor::kNumber,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d646.p() }),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        {
            let num = TypedCodeAssemblerVariable::<Object>::value(var_num);
            // Check if {num} is a Smi or a HeapObject.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(num),
                )),
                return_false,
                goto_hint::kNone,
            );
            let num_heap_object = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                &mut CodeAssembler::Cast_T::<Object>(&raw mut (*this).base.base_CodeAssembler, num, rt::EMPTY.as_ptr()),
            );
            // Check if {num_heap_object} is a HeapNumber.
            rt::local!(if_numisheapnumber, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_numisheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_numisheapnumber = rt::guard(if_numisheapnumber);
            rt::local!(if_numisnotheapnumber, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_numisnotheapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_numisnotheapnumber = rt::guard(if_numisnotheapnumber);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    num_heap_object,
                )),
                if_numisheapnumber,
                if_numisnotheapnumber,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_numisheapnumber);
            // Check if {num_heap_object} contains a NaN.
            let num_value = CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, num_heap_object);
            CodeStubAssembler::BranchIfFloat64IsNaN(
                this as *mut CodeStubAssembler,
                num_value,
                return_true,
                return_false,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_num,
                CodeAssembler::CallBuiltin::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::NonNumberToNumber,
                    TNode::<Object>::new_T::<Context>(context),
                    num_heap_object,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-isnan-number
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-isnan-number
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-isnan-number
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}
