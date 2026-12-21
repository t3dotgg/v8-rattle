// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-intrinsics-generator.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_1877_VALUE;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::tnode::{
    IntPtrT, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint32T, Word32T,
};
use crate::src::common::globals::GotoHint;
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, RegListNodePair};
use crate::src::interpreter::interpreter_intrinsics::IntrinsicId;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSGeneratorObject, ResumeMode};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::False;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::JSAny;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicsGenerator {
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub assembler: Ptr<InterpreterAssembler>,
}

impl IntrinsicsGenerator {
    #[inline]
    pub unsafe fn new(assembler: Ptr<InterpreterAssembler>) -> Self {
        Self { isolate: assembler.isolate(), zone: assembler.zone(), assembler }
    }
}

pub unsafe fn generate_invoke_intrinsic(
    assembler: Ptr<InterpreterAssembler>,
    function_id: TNode<Uint32T>,
    context: TNode<Context>,
    args: Ptr<RegListNodePair>,
) -> TNode<Object> {
    let generator = IntrinsicsGenerator::new(assembler);
    generator.invoke_intrinsic(function_id, context, args)
}

impl IntrinsicsGenerator {
    pub unsafe fn invoke_intrinsic(
        &self,
        function_id: TNode<Uint32T>,
        context: TNode<Context>,
        args: Ptr<RegListNodePair>,
    ) -> TNode<Object> {
        rt::object!(abort = CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.assembler.cast()
            )
        );
        rt::object!(
            async_function_await_caught =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_function_enter =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_function_reject =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_function_resolve =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_generator_await_caught =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_generator_reject =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_generator_resolve =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            async_generator_yield_with_await =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            create_js_generator_object =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            generator_get_resume_mode =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            generator_close = CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            get_import_meta_object =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            copy_data_properties =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            copy_data_properties_with_excluded_properties_on_stack =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            create_iter_result_object =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            generator_yield_result =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            create_async_from_sync_iterator =
                CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut labels: [Ptr<CodeAssemblerLabel>; 17] = [
            async_function_await_caught,
            async_function_enter,
            async_function_reject,
            async_function_resolve,
            async_generator_await_caught,
            async_generator_reject,
            async_generator_resolve,
            async_generator_yield_with_await,
            create_js_generator_object,
            generator_get_resume_mode,
            generator_close,
            get_import_meta_object,
            copy_data_properties,
            copy_data_properties_with_excluded_properties_on_stack,
            create_iter_result_object,
            generator_yield_result,
            create_async_from_sync_iterator,
        ];
        let mut cases: [i32; 17] = [
            IntrinsicId::AsyncFunctionAwait as i32,
            IntrinsicId::AsyncFunctionEnter as i32,
            IntrinsicId::AsyncFunctionReject as i32,
            IntrinsicId::AsyncFunctionResolve as i32,
            IntrinsicId::AsyncGeneratorAwait as i32,
            IntrinsicId::AsyncGeneratorReject as i32,
            IntrinsicId::AsyncGeneratorResolve as i32,
            IntrinsicId::AsyncGeneratorYieldWithAwait as i32,
            IntrinsicId::CreateJSGeneratorObject as i32,
            IntrinsicId::GeneratorGetResumeMode as i32,
            IntrinsicId::GeneratorClose as i32,
            IntrinsicId::GetImportMetaObject as i32,
            IntrinsicId::CopyDataProperties as i32,
            IntrinsicId::CopyDataPropertiesWithExcludedPropertiesOnStack as i32,
            IntrinsicId::CreateIterResultObject as i32,
            IntrinsicId::GeneratorYieldResult as i32,
            IntrinsicId::CreateAsyncFromSyncIterator as i32,
        ];
        self.assembler.switch_i32(
            function_id.to_node_ptr(),
            abort,
            cases.p().cast(),
            labels.p().cast(),
            arraysize!(cases),
        );
        self.assembler.bind(async_function_await_caught);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_function_await(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_function_enter);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_function_enter(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_function_reject);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_function_reject(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_function_resolve);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_function_resolve(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_generator_await_caught);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_generator_await(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_generator_reject);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_generator_reject(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_generator_resolve);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(3, args.reg_count());
        }
        let value = self.async_generator_resolve(args, context, 3);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(async_generator_yield_with_await);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.async_generator_yield_with_await(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(create_js_generator_object);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.create_js_generator_object(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(generator_get_resume_mode);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(1, args.reg_count());
        }
        let value = self.generator_get_resume_mode(args, context, 1);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(generator_close);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(1, args.reg_count());
        }
        let value = self.generator_close(args, context, 1);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(get_import_meta_object);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(0, args.reg_count());
        }
        let value = self.get_import_meta_object(args, context, 0);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(copy_data_properties);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.copy_data_properties(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(copy_data_properties_with_excluded_properties_on_stack);
        let value = self.copy_data_properties_with_excluded_properties_on_stack(args, context, -1);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(create_iter_result_object);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.create_iter_result_object(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(generator_yield_result);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(2, args.reg_count());
        }
        let value = self.generator_yield_result(args, context, 2);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(create_async_from_sync_iterator);
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_arg_count_mismatch(1, args.reg_count());
        }
        let value = self.create_async_from_sync_iterator(args, context, 1);
        if value.to_bool() {
            result.assign(value);
            self.assembler.goto(end);
        }
        self.assembler.bind(abort);
        self.assembler.abort(AbortReason::UnexpectedFunctionIDForInvokeIntrinsic);
        result.assign(TNode::<Object>::from_t_node_undefined_read_only(self.assembler.undefined_constant()));
        self.assembler.goto(end);
        self.assembler.bind(end);
        result.value()
    }

    pub unsafe fn intrinsic_as_builtin_call(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        builtin: Builtin,
        arg_count: i32,
    ) -> TNode<Object> {
        match arg_count {
            1 => self.assembler.call_builtin_with_arg::<Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                self.assembler.load_register_from_register_list(args, 0),
            ),
            2 => self.assembler.call_builtin_with_2_args::<Object, Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                self.assembler.load_register_from_register_list(args, 0),
                self.assembler.load_register_from_register_list(args, 1),
            ),
            3 => self.assembler.call_builtin_with_3_args::<Object, Object, Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                self.assembler.load_register_from_register_list(args, 0),
                self.assembler.load_register_from_register_list(args, 1),
                self.assembler.load_register_from_register_list(args, 2),
            ),
            _ => unreachable!(),
        }
    }

    pub unsafe fn copy_data_properties(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::CopyDataProperties, arg_count)
    }

    pub unsafe fn copy_data_properties_with_excluded_properties_on_stack(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let offset = self.assembler.times_system_pointer_size(self.assembler.int_ptr_constant(1));
        let base = self
            .assembler
            .signed_word_t(TNode::from_t_node_int_ptr_t(self.assembler.int_ptr_sub(args.base_reg_location(), offset)));
        let excluded_property_count = self
            .assembler
            .int_ptr_sub(self.assembler.change_int32_to_int_ptr(args.reg_count()), self.assembler.int_ptr_constant(1));
        self.assembler.call_builtin_with_3_args::<Object, Object, IntPtrT, IntPtrT>(
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode::from_t_node_context(context),
            self.assembler.load_register_from_register_list(args, 0),
            excluded_property_count,
            base,
        )
    }

    pub unsafe fn generator_yield_result(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let value = self.assembler.load_register_from_register_list(args, 0);
        let generator = self.assembler.load_register_from_register_list(args, 1);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.assembler.cast()
            )
        );
        rt::object!(
            allocate = CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            allocate_done = CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check whether the caller asked to skip result allocation
        // (resume_mode == NextTrySkipAlloc).
        let mode = self.assembler.load_object_field(
            Ptr::to(&mut (*self.assembler).cast_t_node::<Object>(generator, Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<HeapObject>(),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
        self.assembler.goto_if(
            TNode::from_t_node(self.assembler.tagged_not_equal(
                TNode::from_t_node_object(mode),
                TNode::from_t_node_smi(self.assembler.smi_constant_resume_mode(ResumeMode::NextTrySkipAlloc)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1877_VALUE.p() }),
            )),
            allocate,
            GotoHint::None,
        );
        // Skip allocation: ack handshake and return bare value.
        self.assembler.store_object_field(
            Ptr::to(&mut (*self.assembler).cast_t_node::<Object>(generator, Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<HeapObject>(),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            self.assembler.smi_constant_resume_mode(ResumeMode::NextAllocSkipped),
        );
        result.assign(value);
        self.assembler.goto(allocate_done);
        self.assembler.bind(allocate);
        result.assign(self.assembler.call_builtin_with_2_args::<Object, Object, ReadOnly<False>>(
            builtin::CreateIterResultObject,
            TNode::from_t_node_context(context),
            value,
            self.assembler.false_constant(),
        ));
        self.assembler.goto(allocate_done);
        self.assembler.bind(allocate_done);
        self.assembler.unchecked_cast_t_node::<Object, Object>(result.value())
    }

    pub unsafe fn create_iter_result_object(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::CreateIterResultObject, arg_count)
    }

    pub unsafe fn create_async_from_sync_iterator(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let sync_iterator = Ptr::to(&mut (*self.assembler).cast_t_node::<Object>(
            self.assembler.load_register_from_register_list(args, 0),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<JSAny>();
        TNode::from_t_node_js_any(self.assembler.create_async_from_sync_iterator(context, sync_iterator))
    }

    pub unsafe fn create_js_generator_object(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::CreateGeneratorObject, arg_count)
    }

    pub unsafe fn generator_get_resume_mode(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let generator = Ptr::to(&mut (*self.assembler).cast_t_node::<Object>(
            self.assembler.load_register_from_register_list(args, 0),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<JSGeneratorObject>();
        let value = self.assembler.load_object_field(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
        value
    }

    pub unsafe fn generator_close(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let generator = Ptr::to(&mut (*self.assembler).cast_t_node::<Object>(
            self.assembler.load_register_from_register_list(args, 0),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<JSGeneratorObject>();
        self.assembler.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            self.assembler.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED),
        );
        TNode::from_t_node_undefined_read_only(self.assembler.undefined_constant())
    }

    pub unsafe fn get_import_meta_object(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.assembler.get_import_meta_object(context)
    }

    pub unsafe fn async_function_await(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncFunctionAwait, arg_count)
    }

    pub unsafe fn async_function_enter(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncFunctionEnter, arg_count)
    }

    pub unsafe fn async_function_reject(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncFunctionReject, arg_count)
    }

    pub unsafe fn async_function_resolve(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncFunctionResolve, arg_count)
    }

    pub unsafe fn async_generator_await(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncGeneratorAwait, arg_count)
    }

    pub unsafe fn async_generator_reject(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncGeneratorReject, arg_count)
    }

    pub unsafe fn async_generator_resolve(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncGeneratorResolve, arg_count)
    }

    pub unsafe fn async_generator_yield_with_await(
        &self,
        args: Ptr<RegListNodePair>,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        self.intrinsic_as_builtin_call(args, context, builtin::AsyncGeneratorYieldWithAwait, arg_count)
    }

    pub unsafe fn abort_if_arg_count_mismatch(&self, expected: i32, actual: TNode<Word32T>) {
        rt::object!(match_ = CodeAssemblerLabel::construct(self.assembler.cast(), CodeAssemblerLabelType::NonDeferred));
        let comparison = self
            .assembler
            .word32_equal_word32_t(actual, TNode::from_t_node_int32_t(self.assembler.int32_constant(expected)));
        self.assembler.goto_if(TNode::from_t_node(comparison), match_, GotoHint::None);
        self.assembler.abort(AbortReason::WrongArgumentCountForInvokeIntrinsic);
        self.assembler.goto(match_);
        self.assembler.bind(match_);
    }
}
