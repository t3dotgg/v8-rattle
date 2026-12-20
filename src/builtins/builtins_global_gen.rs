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
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_12_VALUE, SOURCE_LOCATION_IMPL_1558_VALUE, SOURCE_LOCATION_IMPL_1780_VALUE,
    SOURCE_LOCATION_IMPL_737_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::define_code_stub_assembler_macros::bind;
use crate::src::codegen::tnode::{IntegralT, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, CodeAssemblerVariable,
    TypedCodeAssemblerVariable, cast_2,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::union::MaybeObject;

impl Generate {
    /// https://tc39.es/ecma262/#sec-isfinite-number
    pub unsafe fn GlobalIsFinite(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-isfinite-number
        rt::object!(assembler = GlobalIsFiniteAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GlobalIsFinite".as_ptr(),
            c"../../src/builtins/builtins-global-gen.cc".as_ptr(),
            15,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GlobalIsFinite);
        GlobalIsFiniteAssembler::generate_global_is_finite_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalIsFiniteAssembler {
    pub base: CodeStubAssembler,
}

impl GlobalIsFiniteAssembler {
    pub unsafe fn generate_global_is_finite_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1780_VALUE.p() }),
        );
        rt::object!(
            return_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // We might need to loop once for ToNumber conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_num = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_num as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_num,
            Self::parameter::<Object>(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51::Number,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_737_VALUE.p() }),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        bind!(this, loop_);
        {
            let num = TypedCodeAssemblerVariable::<Object>::value(var_num);
            // Check if {num} is a Smi or a HeapObject.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(num),
                )),
                return_true,
                GotoHint::None,
            );
            let num_heap_object = cast_2!(this, num);
            // Check if {num_heap_object} is a HeapNumber.
            rt::object!(
                if_numisheapnumber = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_numisnotheapnumber = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    num_heap_object,
                )),
                if_numisheapnumber,
                if_numisnotheapnumber,
                BranchHint::None,
            );
            bind!(this, if_numisheapnumber);
            // Check if {num_heap_object} contains a finite, non-NaN value.
            let num_value = CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, num_heap_object);
            CodeStubAssembler::branch_if_float64_is_nan(
                this as *mut CodeStubAssembler,
                CodeAssembler::float64_sub(&raw mut (*this).base.base_code_assembler, num_value, num_value),
                return_false,
                return_true,
            );
            bind!(this, if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            TypedCodeAssemblerVariable::<Object>::assign(
                var_num,
                CodeAssembler::call_builtin_object::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::NonNumberToNumber,
                    TNode::<Object>::from_t_node_context(context),
                    num_heap_object,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        }
        bind!(this, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-isfinite-number
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-isfinite-number
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GlobalIsFiniteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalIsFiniteAssembler) { GlobalIsFiniteAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-isnan-number
    pub unsafe fn GlobalIsNaN(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-isnan-number
        rt::object!(assembler = GlobalIsNaNAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GlobalIsNaN".as_ptr(),
            c"../../src/builtins/builtins-global-gen.cc".as_ptr(),
            64,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GlobalIsNaN);
        GlobalIsNaNAssembler::generate_global_is_nan_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalIsNaNAssembler {
    pub base: CodeStubAssembler,
}

impl GlobalIsNaNAssembler {
    pub unsafe fn generate_global_is_nan_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_12_VALUE.p() }),
        );
        rt::object!(
            return_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // We might need to loop once for ToNumber conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_num = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_num as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_num,
            Self::parameter::<Object>(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52::Number,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1558_VALUE.p() }),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        bind!(this, loop_);
        {
            let num = TypedCodeAssemblerVariable::<Object>::value(var_num);
            // Check if {num} is a Smi or a HeapObject.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(num),
                )),
                return_false,
                GotoHint::None,
            );
            let num_heap_object = cast_2!(this, num);
            // Check if {num_heap_object} is a HeapNumber.
            rt::object!(
                if_numisheapnumber = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_numisnotheapnumber = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    num_heap_object,
                )),
                if_numisheapnumber,
                if_numisnotheapnumber,
                BranchHint::None,
            );
            bind!(this, if_numisheapnumber);
            // Check if {num_heap_object} contains a NaN.
            let num_value = CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, num_heap_object);
            CodeStubAssembler::branch_if_float64_is_nan(
                this as *mut CodeStubAssembler,
                num_value,
                return_true,
                return_false,
            );
            bind!(this, if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            TypedCodeAssemblerVariable::<Object>::assign(
                var_num,
                CodeAssembler::call_builtin_object::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::NonNumberToNumber,
                    TNode::<Object>::from_t_node_context(context),
                    num_heap_object,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        }
        bind!(this, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-isnan-number
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-isnan-number
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GlobalIsNaNAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalIsNaNAssembler) { GlobalIsNaNAssembler::destroy(this) }
}
