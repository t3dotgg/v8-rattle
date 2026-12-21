// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/js-trampoline-assembler.cc, src/builtins/js-trampoline-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1277_VALUE, SOURCE_LOCATION_IMPL_1280_VALUE, SOURCE_LOCATION_IMPL_1298_VALUE,
    SOURCE_LOCATION_IMPL_1325_VALUE, SOURCE_LOCATION_IMPL_1421_VALUE, SOURCE_LOCATION_IMPL_1461_VALUE,
    SOURCE_LOCATION_IMPL_1698_VALUE, SOURCE_LOCATION_IMPL_1999_VALUE, SOURCE_LOCATION_IMPL_2083_VALUE,
    SOURCE_LOCATION_IMPL_316_VALUE, SOURCE_LOCATION_IMPL_369_VALUE, SOURCE_LOCATION_IMPL_37_VALUE,
    SOURCE_LOCATION_IMPL_388_VALUE, SOURCE_LOCATION_IMPL_401_VALUE, SOURCE_LOCATION_IMPL_420_VALUE,
    SOURCE_LOCATION_IMPL_42_VALUE, SOURCE_LOCATION_IMPL_512_VALUE, SOURCE_LOCATION_IMPL_587_VALUE,
    SOURCE_LOCATION_IMPL_589_VALUE, SOURCE_LOCATION_IMPL_61_VALUE, SOURCE_LOCATION_IMPL_62_VALUE,
    SOURCE_LOCATION_IMPL_672_VALUE, SOURCE_LOCATION_IMPL_697_VALUE, SOURCE_LOCATION_IMPL_719_VALUE,
    SOURCE_LOCATION_IMPL_736_VALUE, SOURCE_LOCATION_IMPL_813_VALUE, SOURCE_LOCATION_IMPL_852_VALUE,
    SOURCE_LOCATION_IMPL_942_VALUE, SOURCE_LOCATION_IMPL_975_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::JSTrampolineDescriptorParameterIndices;
use crate::src::codegen::tnode::{Int32T, JSDispatchHandleT, PHI_MACHINE_REPRESENTATION_OF, TNode, Uint16T};
use crate::src::common::globals::GotoHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Provides helpers which assume parameters according to the JavaScript calling
/// conventions (`JSTrampolineDescriptor`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTrampolineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(JSTrampolineAssembler, base: CodeStubAssembler);

impl JSTrampolineAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub unsafe fn tail_call_js_function(&self, function: TNode<JSFunction>, expected_parameter_count: TNode<Uint16T>) {
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_37_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_852_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // tail_call_js_code will load the code from the dispatch table.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn load_incoming_parameter_count(&self) -> TNode<Uint16T> {
        // TODO(crbug.com/465487205): Until incoming JSDispatchHandles are kept alive
        // via the stack, the parameter count must be loaded at the very start of the
        // builtin before any runtime call or stack check can trigger a GC and sweep
        // an unrooted dispatch table entry.
        rt::dcheck!(CodeAssembler::is_at_start(self));
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        self.load_parameter_count_from_js_dispatch_table(dispatch_handle)
    }
}

impl Generate {
    pub unsafe fn CompileLazy(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CompileLazyAssembler::construct(state));
        state.set_initial_debug_information(
            c"CompileLazy".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            57,
        );
        assembler.emit_builtin_prolog(builtin::CompileLazy);
        assembler.generate_compile_lazy_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLazyAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(CompileLazyAssembler, base: JSTrampolineAssembler);

impl CompileLazyAssembler {
    pub unsafe fn generate_compile_lazy_impl(&self) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_316_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_42_VALUE.p() }),
        );
        // First lookup code, maybe we don't need to compile!
        rt::object!(
            compile_function =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Check the code object for the SFI. If SFI's code entry points to
        // compile_lazy, then we need to lazy compile regardless of the function or
        // tiering state.
        let shared = cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_function(function),
                offset_of!(JSFunction, shared_function_info) as i32
            ),
            Object,
            SharedFunctionInfo
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint16T>,
            sfi_data_type = TypedCodeAssemblerVariable::<Uint16T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        self.get_shared_function_info_code(shared, sfi_data_type, compile_function);
        let feedback_cell_value = self.load_feedback_cell_value(function);
        // If feedback cell isn't initialized, compile function
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(feedback_cell_value),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_719_VALUE.p() }),
            )),
            compile_function,
            GotoHint::None,
        );
        rt::object!(
            maybe_use_sfi_code =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If there is no feedback, don't check for optimized code.
        self.goto_if(
            TNode::from_t_node(
                self.has_instance_type(feedback_cell_value, instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE),
            ),
            maybe_use_sfi_code,
            GotoHint::None,
        );
        // If it isn't undefined or fixed array it must be a feedback vector.
        self.goto(maybe_use_sfi_code);
        // At this point we have a candidate InstructionStream object. It's *not* a
        // cached optimized InstructionStream object (we'd have tail-called it above).
        // A usual case would be the InterpreterEntryTrampoline to start executing
        // existing bytecode.
        self.bind(maybe_use_sfi_code);
        // In the leaptiering case, we now simply install the code of the SFI on the
        // function's dispatch table entry and call it. Installing the code is
        // necessary as the dispatch table entry may still contain the compile_lazy
        // builtin at this point (we can only update dispatch table code from C++).
        self.call_runtime_with_arg_2::<Object, JSFunction>(
            FunctionId::InstallSFICode,
            TNode::from_t_node_context(context),
            function,
        );
        self.tail_call_js_function(function, expected_parameter_count);
        self.bind(compile_function);
        self.call_runtime_with_arg_2::<Object, JSFunction>(
            FunctionId::CompileLazy,
            TNode::from_t_node_context(context),
            function,
        );
        self.tail_call_js_function(function, expected_parameter_count);
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CompileLazyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileLazyAssembler) { CompileLazyAssembler::destroy(&*this) }
}

impl JSTrampolineAssembler {
    pub unsafe fn tiering_builtin_impl(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1277_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_62_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1280_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_2(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_672_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1999_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2083_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_3(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_587_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_589_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_388_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_4(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_697_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_61_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1461_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_5(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1698_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_369_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1325_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_6(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_401_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_512_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_736_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_7(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1298_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_813_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1421_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }

    pub unsafe fn tiering_builtin_impl_8(&self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = self.load_incoming_parameter_count();
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_975_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_942_VALUE.p() }),
        );
        let argc =
            self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32);
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_420_VALUE.p() }),
        );
        let dispatch_handle = self
            .unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle as i32);
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        self.tail_call_js_code(context, function, new_target, argc, dispatch_handle, expected_parameter_count);
    }
}

impl Generate {
    pub unsafe fn FunctionLogNextExecution(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = FunctionLogNextExecutionAssembler::construct(state));
        state.set_initial_debug_information(
            c"FunctionLogNextExecution".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            144,
        );
        assembler.emit_builtin_prolog(builtin::FunctionLogNextExecution);
        assembler.generate_function_log_next_execution_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLogNextExecutionAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(FunctionLogNextExecutionAssembler, base: JSTrampolineAssembler);

impl FunctionLogNextExecutionAssembler {
    pub unsafe fn generate_function_log_next_execution_impl(&self) {
        self.tiering_builtin_impl(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_arg_2::<Object, JSFunction>(
                FunctionId::FunctionLogNextExecution,
                TNode::from_t_node_context(context),
                function,
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for FunctionLogNextExecutionAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionLogNextExecutionAssembler) {
        FunctionLogNextExecutionAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StartMaglevOptimizeJob(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StartMaglevOptimizeJobAssembler::construct(state));
        state.set_initial_debug_information(
            c"StartMaglevOptimizeJob".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            150,
        );
        assembler.emit_builtin_prolog(builtin::StartMaglevOptimizeJob);
        assembler.generate_start_maglev_optimize_job_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartMaglevOptimizeJobAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(StartMaglevOptimizeJobAssembler, base: JSTrampolineAssembler);

impl StartMaglevOptimizeJobAssembler {
    pub unsafe fn generate_start_maglev_optimize_job_impl(&self) {
        self.tiering_builtin_impl_2(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_arg_2::<Object, JSFunction>(
                FunctionId::StartMaglevOptimizeJob,
                TNode::from_t_node_context(context),
                function,
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for StartMaglevOptimizeJobAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartMaglevOptimizeJobAssembler) { StartMaglevOptimizeJobAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn StartTurbofanOptimizeJob(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StartTurbofanOptimizeJobAssembler::construct(state));
        state.set_initial_debug_information(
            c"StartTurbofanOptimizeJob".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            156,
        );
        assembler.emit_builtin_prolog(builtin::StartTurbofanOptimizeJob);
        assembler.generate_start_turbofan_optimize_job_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTurbofanOptimizeJobAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(StartTurbofanOptimizeJobAssembler, base: JSTrampolineAssembler);

impl StartTurbofanOptimizeJobAssembler {
    pub unsafe fn generate_start_turbofan_optimize_job_impl(&self) {
        self.tiering_builtin_impl_3(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_arg_2::<Object, JSFunction>(
                FunctionId::StartTurbofanOptimizeJob,
                TNode::from_t_node_context(context),
                function,
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for StartTurbofanOptimizeJobAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartTurbofanOptimizeJobAssembler) {
        StartTurbofanOptimizeJobAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn OptimizeMaglevEager(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = OptimizeMaglevEagerAssembler::construct(state));
        state.set_initial_debug_information(
            c"OptimizeMaglevEager".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            162,
        );
        assembler.emit_builtin_prolog(builtin::OptimizeMaglevEager);
        assembler.generate_optimize_maglev_eager_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMaglevEagerAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(OptimizeMaglevEagerAssembler, base: JSTrampolineAssembler);

impl OptimizeMaglevEagerAssembler {
    pub unsafe fn generate_optimize_maglev_eager_impl(&self) {
        self.tiering_builtin_impl_4(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_arg_2::<Object, JSFunction>(
                FunctionId::OptimizeMaglevEager,
                TNode::from_t_node_context(context),
                function,
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for OptimizeMaglevEagerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizeMaglevEagerAssembler) { OptimizeMaglevEagerAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn OptimizeTurbofanEager(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = OptimizeTurbofanEagerAssembler::construct(state));
        state.set_initial_debug_information(
            c"OptimizeTurbofanEager".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            168,
        );
        assembler.emit_builtin_prolog(builtin::OptimizeTurbofanEager);
        assembler.generate_optimize_turbofan_eager_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeTurbofanEagerAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(OptimizeTurbofanEagerAssembler, base: JSTrampolineAssembler);

impl OptimizeTurbofanEagerAssembler {
    pub unsafe fn generate_optimize_turbofan_eager_impl(&self) {
        self.tiering_builtin_impl_5(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_arg_2::<Object, JSFunction>(
                FunctionId::OptimizeTurbofanEager,
                TNode::from_t_node_context(context),
                function,
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for OptimizeTurbofanEagerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizeTurbofanEagerAssembler) { OptimizeTurbofanEagerAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn MarkLazyDeoptimized(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MarkLazyDeoptimizedAssembler::construct(state));
        state.set_initial_debug_information(
            c"MarkLazyDeoptimized".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            174,
        );
        assembler.emit_builtin_prolog(builtin::MarkLazyDeoptimized);
        assembler.generate_mark_lazy_deoptimized_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkLazyDeoptimizedAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(MarkLazyDeoptimizedAssembler, base: JSTrampolineAssembler);

impl MarkLazyDeoptimizedAssembler {
    pub unsafe fn generate_mark_lazy_deoptimized_impl(&self) {
        self.tiering_builtin_impl_6(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_2_args_2::<Object, JSFunction, Smi>(
                FunctionId::MarkLazyDeoptimizedOrFlushed,
                TNode::from_t_node_context(context),
                function,
                /* reoptimize */ self.smi_constant_i32(false as i32),
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for MarkLazyDeoptimizedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkLazyDeoptimizedAssembler) { MarkLazyDeoptimizedAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn MarkReoptimizeLazyDeoptimized(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MarkReoptimizeLazyDeoptimizedAssembler::construct(state));
        state.set_initial_debug_information(
            c"MarkReoptimizeLazyDeoptimized".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            181,
        );
        assembler.emit_builtin_prolog(builtin::MarkReoptimizeLazyDeoptimized);
        assembler.generate_mark_reoptimize_lazy_deoptimized_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkReoptimizeLazyDeoptimizedAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(MarkReoptimizeLazyDeoptimizedAssembler, base: JSTrampolineAssembler);

impl MarkReoptimizeLazyDeoptimizedAssembler {
    pub unsafe fn generate_mark_reoptimize_lazy_deoptimized_impl(&self) {
        self.tiering_builtin_impl_7(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_2_args_2::<Object, JSFunction, Smi>(
                FunctionId::MarkLazyDeoptimizedOrFlushed,
                TNode::from_t_node_context(context),
                function,
                /* reoptimize */ self.smi_constant_i32(true as i32),
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for MarkReoptimizeLazyDeoptimizedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkReoptimizeLazyDeoptimizedAssembler) {
        MarkReoptimizeLazyDeoptimizedAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn MarkFlushed(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MarkFlushedAssembler::construct(state));
        state.set_initial_debug_information(
            c"MarkFlushed".p(),
            c"../../src/builtins/js-trampoline-assembler.cc".p(),
            188,
        );
        assembler.emit_builtin_prolog(builtin::MarkFlushed);
        assembler.generate_mark_flushed_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkFlushedAssembler {
    pub base: JSTrampolineAssembler,
}

rt::derives!(MarkFlushedAssembler, base: JSTrampolineAssembler);

impl MarkFlushedAssembler {
    pub unsafe fn generate_mark_flushed_impl(&self) {
        self.tiering_builtin_impl_8(move |context: TNode<Context>, function: TNode<JSFunction>| {
            self.call_runtime_with_2_args_2::<Object, JSFunction, Smi>(
                FunctionId::MarkLazyDeoptimizedOrFlushed,
                TNode::from_t_node_context(context),
                function,
                /* reoptimize */ self.smi_constant_i32(false as i32),
            );
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTrampolineAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { JSTrampolineAssembler::construct(self, state); }
}

impl rt::Destroy for MarkFlushedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkFlushedAssembler) { MarkFlushedAssembler::destroy(&*this) }
}
