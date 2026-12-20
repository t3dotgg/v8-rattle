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
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1118_VALUE, SOURCE_LOCATION_IMPL_1152_VALUE, SOURCE_LOCATION_IMPL_128_VALUE,
    SOURCE_LOCATION_IMPL_1301_VALUE, SOURCE_LOCATION_IMPL_1357_VALUE, SOURCE_LOCATION_IMPL_1375_VALUE,
    SOURCE_LOCATION_IMPL_1388_VALUE, SOURCE_LOCATION_IMPL_1400_VALUE, SOURCE_LOCATION_IMPL_1448_VALUE,
    SOURCE_LOCATION_IMPL_1696_VALUE, SOURCE_LOCATION_IMPL_1730_VALUE, SOURCE_LOCATION_IMPL_1765_VALUE,
    SOURCE_LOCATION_IMPL_1809_VALUE, SOURCE_LOCATION_IMPL_1853_VALUE, SOURCE_LOCATION_IMPL_1854_VALUE,
    SOURCE_LOCATION_IMPL_1873_VALUE, SOURCE_LOCATION_IMPL_2011_VALUE, SOURCE_LOCATION_IMPL_259_VALUE,
    SOURCE_LOCATION_IMPL_362_VALUE, SOURCE_LOCATION_IMPL_372_VALUE, SOURCE_LOCATION_IMPL_417_VALUE,
    SOURCE_LOCATION_IMPL_533_VALUE, SOURCE_LOCATION_IMPL_567_VALUE, SOURCE_LOCATION_IMPL_570_VALUE,
    SOURCE_LOCATION_IMPL_699_VALUE, SOURCE_LOCATION_IMPL_77_VALUE, SOURCE_LOCATION_IMPL_810_VALUE,
    SOURCE_LOCATION_IMPL_822_VALUE, SOURCE_LOCATION_IMPL_838_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::define_code_stub_assembler_macros::bind_2;
use crate::src::codegen::interface_descriptors::JSTrampolineDescriptorParameterIndices;
use crate::src::codegen::tnode::{Int32T, IntegralT, JSDispatchHandleT, PHI_MACHINE_REPRESENTATION_OF, TNode, Uint16T};
use crate::src::common::globals::GotoHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

/// Provides helpers which assume parameters according to the JavaScript calling
/// conventions (`JSTrampolineDescriptor`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl JSTrampolineAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn tail_call_js_function(
        this: *mut Self,
        function: TNode<JSFunction>,
        expected_parameter_count: TNode<Uint16T>,
    ) {
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1853_VALUE.p() }),
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_567_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // tail_call_js_code will load the code from the dispatch table.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn load_incoming_parameter_count(this: *mut Self) -> TNode<Uint16T> {
        // TODO(crbug.com/465487205): Until incoming JSDispatchHandles are kept alive
        // via the stack, the parameter count must be loaded at the very start of the
        // builtin before any runtime call or stack check can trigger a GC and sweep
        // an unrooted dispatch table entry.
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        CodeStubAssembler::load_parameter_count_from_js_dispatch_table(this as *mut CodeStubAssembler, dispatch_handle)
    }
}

impl Generate {
    pub unsafe fn CompileLazy(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CompileLazyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CompileLazy".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            57,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CompileLazy);
        CompileLazyAssembler::generate_compile_lazy_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLazyAssembler {
    pub base: JSTrampolineAssembler,
}

impl CompileLazyAssembler {
    pub unsafe fn generate_compile_lazy_impl(this: *mut Self) {
        let expected_parameter_count =
            JSTrampolineAssembler::load_incoming_parameter_count(this as *mut JSTrampolineAssembler);
        let function = Self::parameter::<JSFunction>(
            this,
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1388_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            JSTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_822_VALUE.p() }),
        );
        // First lookup code, maybe we don't need to compile!
        rt::object!(
            compile_function = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Check the code object for the SFI. If SFI's code entry points to
        // compile_lazy, then we need to lazy compile regardless of the function or
        // tiering state.
        let shared = <CodeAssemblerCheckedNode<Object, true>>::to_shared_function_info_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_function(function),
                    offset_of!(JSFunction, shared_function_info) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint16T>,
            sfi_data_type = TypedCodeAssemblerVariable::<Uint16T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        CodeStubAssembler::get_shared_function_info_code(
            &raw mut (*this).base.base,
            shared,
            sfi_data_type,
            compile_function,
        );
        let feedback_cell_value = CodeStubAssembler::load_feedback_cell_value(&raw mut (*this).base.base, function);
        // If feedback cell isn't initialized, compile function
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_heap_object(feedback_cell_value),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_128_VALUE.p() }),
            )),
            compile_function,
            GotoHint::None,
        );
        rt::object!(
            maybe_use_sfi_code = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // If there is no feedback, don't check for optimized code.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_instance_type(
                &raw mut (*this).base.base,
                feedback_cell_value,
                instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE,
            )),
            maybe_use_sfi_code,
            GotoHint::None,
        );
        // If it isn't undefined or fixed array it must be a feedback vector.
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, maybe_use_sfi_code);
        // At this point we have a candidate InstructionStream object. It's *not* a
        // cached optimized InstructionStream object (we'd have tail-called it above).
        // A usual case would be the InterpreterEntryTrampoline to start executing
        // existing bytecode.
        bind_2!(this, maybe_use_sfi_code);
        // In the leaptiering case, we now simply install the code of the SFI on the
        // function's dispatch table entry and call it. Installing the code is
        // necessary as the dispatch table entry may still contain the compile_lazy
        // builtin at this point (we can only update dispatch table code from C++).
        CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::InstallSFICode,
            TNode::<Object>::from_t_node_context(context),
            function,
        );
        JSTrampolineAssembler::tail_call_js_function(
            this as *mut JSTrampolineAssembler,
            function,
            expected_parameter_count,
        );
        bind_2!(this, compile_function);
        CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::CompileLazy,
            TNode::<Object>::from_t_node_context(context),
            function,
        );
        JSTrampolineAssembler::tail_call_js_function(
            this as *mut JSTrampolineAssembler,
            function,
            expected_parameter_count,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CompileLazyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileLazyAssembler) { CompileLazyAssembler::destroy(this) }
}

impl JSTrampolineAssembler {
    pub unsafe fn tiering_builtin_impl(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1448_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1696_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2011_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_2(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1118_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_570_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_838_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_3(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1730_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1854_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1400_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_4(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_77_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1152_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_533_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_5(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_699_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1873_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_372_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_6(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1809_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1357_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1375_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_7(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_259_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_810_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_362_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn tiering_builtin_impl_8(this: *mut Self, impl_: impl Fn(TNode<Context>, TNode<JSFunction>) + Copy) {
        let expected_parameter_count = Self::load_incoming_parameter_count(this);
        let function = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_417_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1301_VALUE.p() }),
        );
        let argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1765_VALUE.p() }),
        );
        let dispatch_handle = CodeAssembler::unchecked_parameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_code_assembler,
            JSTrampolineDescriptorParameterIndices::DispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        impl_(context, function);
        // The dispatch handle of the function shouldn't change.
        // tail_call_js_code will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::tail_call_js_code(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }
}

impl Generate {
    pub unsafe fn FunctionLogNextExecution(state: *mut CodeAssemblerState) {
        rt::object!(assembler = FunctionLogNextExecutionAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FunctionLogNextExecution".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            144,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::FunctionLogNextExecution);
        FunctionLogNextExecutionAssembler::generate_function_log_next_execution_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLogNextExecutionAssembler {
    pub base: JSTrampolineAssembler,
}

impl FunctionLogNextExecutionAssembler {
    pub unsafe fn generate_function_log_next_execution_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::FunctionLogNextExecution,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for FunctionLogNextExecutionAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionLogNextExecutionAssembler) { FunctionLogNextExecutionAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StartMaglevOptimizeJob(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StartMaglevOptimizeJobAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StartMaglevOptimizeJob".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            150,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StartMaglevOptimizeJob);
        StartMaglevOptimizeJobAssembler::generate_start_maglev_optimize_job_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartMaglevOptimizeJobAssembler {
    pub base: JSTrampolineAssembler,
}

impl StartMaglevOptimizeJobAssembler {
    pub unsafe fn generate_start_maglev_optimize_job_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_2(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::StartMaglevOptimizeJob,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for StartMaglevOptimizeJobAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartMaglevOptimizeJobAssembler) { StartMaglevOptimizeJobAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StartTurbofanOptimizeJob(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StartTurbofanOptimizeJobAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StartTurbofanOptimizeJob".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            156,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StartTurbofanOptimizeJob);
        StartTurbofanOptimizeJobAssembler::generate_start_turbofan_optimize_job_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTurbofanOptimizeJobAssembler {
    pub base: JSTrampolineAssembler,
}

impl StartTurbofanOptimizeJobAssembler {
    pub unsafe fn generate_start_turbofan_optimize_job_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_3(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::StartTurbofanOptimizeJob,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for StartTurbofanOptimizeJobAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartTurbofanOptimizeJobAssembler) { StartTurbofanOptimizeJobAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn OptimizeMaglevEager(state: *mut CodeAssemblerState) {
        rt::object!(assembler = OptimizeMaglevEagerAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"OptimizeMaglevEager".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            162,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::OptimizeMaglevEager);
        OptimizeMaglevEagerAssembler::generate_optimize_maglev_eager_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMaglevEagerAssembler {
    pub base: JSTrampolineAssembler,
}

impl OptimizeMaglevEagerAssembler {
    pub unsafe fn generate_optimize_maglev_eager_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_4(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::OptimizeMaglevEager,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for OptimizeMaglevEagerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizeMaglevEagerAssembler) { OptimizeMaglevEagerAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn OptimizeTurbofanEager(state: *mut CodeAssemblerState) {
        rt::object!(assembler = OptimizeTurbofanEagerAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"OptimizeTurbofanEager".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            168,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::OptimizeTurbofanEager);
        OptimizeTurbofanEagerAssembler::generate_optimize_turbofan_eager_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeTurbofanEagerAssembler {
    pub base: JSTrampolineAssembler,
}

impl OptimizeTurbofanEagerAssembler {
    pub unsafe fn generate_optimize_turbofan_eager_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_5(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::OptimizeTurbofanEager,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for OptimizeTurbofanEagerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizeTurbofanEagerAssembler) { OptimizeTurbofanEagerAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn MarkLazyDeoptimized(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MarkLazyDeoptimizedAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MarkLazyDeoptimized".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            174,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::MarkLazyDeoptimized);
        MarkLazyDeoptimizedAssembler::generate_mark_lazy_deoptimized_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkLazyDeoptimizedAssembler {
    pub base: JSTrampolineAssembler,
}

impl MarkLazyDeoptimizedAssembler {
    pub unsafe fn generate_mark_lazy_deoptimized_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_6(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_function_id::<JSFunction, Smi, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::MarkLazyDeoptimizedOrFlushed,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                    /* reoptimize */
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, false as i32),
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for MarkLazyDeoptimizedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkLazyDeoptimizedAssembler) { MarkLazyDeoptimizedAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn MarkReoptimizeLazyDeoptimized(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MarkReoptimizeLazyDeoptimizedAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MarkReoptimizeLazyDeoptimized".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            181,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::MarkReoptimizeLazyDeoptimized);
        MarkReoptimizeLazyDeoptimizedAssembler::generate_mark_reoptimize_lazy_deoptimized_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkReoptimizeLazyDeoptimizedAssembler {
    pub base: JSTrampolineAssembler,
}

impl MarkReoptimizeLazyDeoptimizedAssembler {
    pub unsafe fn generate_mark_reoptimize_lazy_deoptimized_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_7(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_function_id::<JSFunction, Smi, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::MarkLazyDeoptimizedOrFlushed,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                    /* reoptimize */
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, true as i32),
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for MarkReoptimizeLazyDeoptimizedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkReoptimizeLazyDeoptimizedAssembler) {
        MarkReoptimizeLazyDeoptimizedAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn MarkFlushed(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MarkFlushedAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MarkFlushed".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            188,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::MarkFlushed);
        MarkFlushedAssembler::generate_mark_flushed_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkFlushedAssembler {
    pub base: JSTrampolineAssembler,
}

impl MarkFlushedAssembler {
    pub unsafe fn generate_mark_flushed_impl(this: *mut Self) {
        JSTrampolineAssembler::tiering_builtin_impl_8(
            this as *mut JSTrampolineAssembler,
            move |context: TNode<Context>, function: TNode<JSFunction>| {
                CodeAssembler::call_runtime_function_id::<JSFunction, Smi, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::MarkLazyDeoptimizedOrFlushed,
                    TNode::<Object>::from_t_node_context(context),
                    function,
                    /* reoptimize */
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, false as i32),
                );
            },
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSTrampolineAssembler::destroy(this as *mut JSTrampolineAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::construct(this as *mut JSTrampolineAssembler, state);
    }
}

impl rt::Destroy for MarkFlushedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkFlushedAssembler) { MarkFlushedAssembler::destroy(this) }
}
