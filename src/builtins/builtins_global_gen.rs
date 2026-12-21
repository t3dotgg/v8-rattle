// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-global-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1284_VALUE, SOURCE_LOCATION_IMPL_1950_VALUE, SOURCE_LOCATION_IMPL_1952_VALUE,
    SOURCE_LOCATION_IMPL_716_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use rt::{Place as _, Ptr, Text as _};

impl Generate {
    /// https://tc39.es/ecma262/#sec-isfinite-number
    pub unsafe fn GlobalIsFinite(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-isfinite-number
        rt::object!(assembler = GlobalIsFiniteAssembler::construct(state));
        state.set_initial_debug_information(
            c"GlobalIsFinite".p(),
            c"../../src/builtins/builtins-global-gen.cc".p(),
            15,
        );
        assembler.emit_builtin_prolog(builtin::GlobalIsFinite);
        assembler.generate_global_is_finite_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalIsFiniteAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GlobalIsFiniteAssembler, base: CodeStubAssembler);

impl GlobalIsFiniteAssembler {
    pub unsafe fn generate_global_is_finite_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_716_VALUE.p() }),
        );
        rt::object!(
            return_true =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // We might need to loop once for ToNumber conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_num = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_num.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        var_num.assign(self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51::Number,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1284_VALUE.p() }),
        ));
        self.goto(loop_);
        self.bind(loop_);
        {
            let num = var_num.value();
            // Check if {num} is a Smi or a HeapObject.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(num))),
                return_true,
                GotoHint::None,
            );
            let num_heap_object = cast!(self, num, Object, HeapObject);
            // Check if {num_heap_object} is a HeapNumber.
            rt::object!(
                if_numisheapnumber =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_numisnotheapnumber =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(num_heap_object)),
                if_numisheapnumber,
                if_numisnotheapnumber,
                BranchHint::None,
            );
            self.bind(if_numisheapnumber);
            // Check if {num_heap_object} contains a finite, non-NaN value.
            let num_value = self.load_heap_number_value(num_heap_object);
            self.branch_if_float64_is_nan(self.float64_sub(num_value, num_value), return_false, return_true);
            self.bind(if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            var_num.assign(self.call_builtin_with_arg::<Object, HeapObject>(
                builtin::NonNumberToNumber,
                TNode::from_t_node_context(context),
                num_heap_object,
            ));
            self.goto(loop_);
        }
        self.bind(return_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-isfinite-number
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-isfinite-number
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for GlobalIsFiniteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalIsFiniteAssembler) { GlobalIsFiniteAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-isnan-number
    pub unsafe fn GlobalIsNaN(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-isnan-number
        rt::object!(assembler = GlobalIsNaNAssembler::construct(state));
        state.set_initial_debug_information(c"GlobalIsNaN".p(), c"../../src/builtins/builtins-global-gen.cc".p(), 64);
        assembler.emit_builtin_prolog(builtin::GlobalIsNaN);
        assembler.generate_global_is_nan_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalIsNaNAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GlobalIsNaNAssembler, base: CodeStubAssembler);

impl GlobalIsNaNAssembler {
    pub unsafe fn generate_global_is_nan_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1950_VALUE.p() }),
        );
        rt::object!(
            return_true =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // We might need to loop once for ToNumber conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_num = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_num.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        var_num.assign(self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52::Number,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1952_VALUE.p() }),
        ));
        self.goto(loop_);
        self.bind(loop_);
        {
            let num = var_num.value();
            // Check if {num} is a Smi or a HeapObject.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(num))),
                return_false,
                GotoHint::None,
            );
            let num_heap_object = cast!(self, num, Object, HeapObject);
            // Check if {num_heap_object} is a HeapNumber.
            rt::object!(
                if_numisheapnumber =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_numisnotheapnumber =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(num_heap_object)),
                if_numisheapnumber,
                if_numisnotheapnumber,
                BranchHint::None,
            );
            self.bind(if_numisheapnumber);
            // Check if {num_heap_object} contains a NaN.
            let num_value = self.load_heap_number_value(num_heap_object);
            self.branch_if_float64_is_nan(num_value, return_true, return_false);
            self.bind(if_numisnotheapnumber);
            // Need to convert {num_heap_object} to a Number first.
            var_num.assign(self.call_builtin_with_arg::<Object, HeapObject>(
                builtin::NonNumberToNumber,
                TNode::from_t_node_context(context),
                num_heap_object,
            ));
            self.goto(loop_);
        }
        self.bind(return_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-isnan-number
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-isnan-number
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for GlobalIsNaNAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalIsNaNAssembler) { GlobalIsNaNAssembler::destroy(&*this) }
}
