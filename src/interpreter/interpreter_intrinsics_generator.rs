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
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_311_VALUE;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{
    IntPtrT, IntegralT, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint32T, Word32T, WordT,
};
use crate::src::common::globals::GotoHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable,
};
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
use crate::src::objects::union::UnionHeapObject;
use crate::src::zone::zone::Zone;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicsGenerator {
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub assembler: *mut InterpreterAssembler,
}

impl IntrinsicsGenerator {
    #[inline]
    pub unsafe fn new(assembler: *mut InterpreterAssembler) -> Self {
        Self {
            isolate: CodeAssembler::isolate(assembler as *const CodeAssembler),
            zone: CodeAssembler::zone(assembler as *const CodeAssembler),
            assembler,
        }
    }
}

pub unsafe fn generate_invoke_intrinsic(
    assembler: *mut InterpreterAssembler,
    function_id: TNode<Uint32T>,
    context: TNode<Context>,
    args: *const RegListNodePair,
) -> TNode<Object> {
    let mut generator = IntrinsicsGenerator::new(assembler);
    IntrinsicsGenerator::invoke_intrinsic(&raw mut generator, function_id, context, args)
}

impl IntrinsicsGenerator {
    pub unsafe fn invoke_intrinsic(
        this: *mut Self,
        function_id: TNode<Uint32T>,
        context: TNode<Context>,
        args: *const RegListNodePair,
    ) -> TNode<Object> {
        rt::object!(
            abort = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                (*this).assembler as *mut CodeAssembler
            )
        );
        rt::object!(
            async_function_await_caught = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_function_enter = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_function_reject = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_function_resolve = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_generator_await_caught = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_generator_reject = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_generator_resolve = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            async_generator_yield_with_await = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            create_js_generator_object = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            generator_get_resume_mode = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            generator_close = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            get_import_meta_object = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            copy_data_properties = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            copy_data_properties_with_excluded_properties_on_stack = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            create_iter_result_object = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            generator_yield_result = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            create_async_from_sync_iterator = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut labels: [*mut CodeAssemblerLabel; 17] = [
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
        CodeAssembler::switch_i32(
            (*this).assembler as *mut CodeAssembler,
            function_id.to_node_ptr(),
            abort,
            &raw mut cases as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            arraysize!(cases),
        );
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_function_await_caught);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_function_await(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_function_enter);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_function_enter(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_function_reject);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_function_reject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_function_resolve);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_function_resolve(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_generator_await_caught);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_generator_await(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_generator_reject);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_generator_reject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_generator_resolve);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 3, (*args).reg_count());
        }
        let value = Self::async_generator_resolve(this, args, context, 3);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, async_generator_yield_with_await);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::async_generator_yield_with_await(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, create_js_generator_object);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::create_js_generator_object(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, generator_get_resume_mode);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 1, (*args).reg_count());
        }
        let value = Self::generator_get_resume_mode(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, generator_close);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 1, (*args).reg_count());
        }
        let value = Self::generator_close(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, get_import_meta_object);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 0, (*args).reg_count());
        }
        let value = Self::get_import_meta_object(this, args, context, 0);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, copy_data_properties);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::copy_data_properties(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind(
            (*this).assembler as *mut CodeStubAssembler,
            copy_data_properties_with_excluded_properties_on_stack,
        );
        let value = Self::copy_data_properties_with_excluded_properties_on_stack(this, args, context, -1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, create_iter_result_object);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::create_iter_result_object(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, generator_yield_result);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 2, (*args).reg_count());
        }
        let value = Self::generator_yield_result(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, create_async_from_sync_iterator);
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::abort_if_arg_count_mismatch(this, 1, (*args).reg_count());
        }
        let value = Self::create_async_from_sync_iterator(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::assign(result, value);
            CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        }
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, abort);
        InterpreterAssembler::abort((*this).assembler, AbortReason::UnexpectedFunctionIDForInvokeIntrinsic);
        TypedCodeAssemblerVariable::<Object>::assign(
            result,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                (*this).assembler as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto((*this).assembler as *mut CodeAssembler, end);
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::<Object>::value(result)
    }

    pub unsafe fn intrinsic_as_builtin_call(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        builtin: Builtin,
        arg_count: i32,
    ) -> TNode<Object> {
        match arg_count {
            1 => CodeAssembler::call_builtin_object::<Object>(
                (*this).assembler as *mut CodeAssembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
            ),
            2 => CodeAssembler::call_builtin::<Object, Object, Object>(
                (*this).assembler as *mut CodeAssembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 1),
            ),
            3 => CodeAssembler::call_builtin_t_node_object::<Object, Object, Object, Object>(
                (*this).assembler as *mut CodeAssembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 1),
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 2),
            ),
            _ => unreachable!(),
        }
    }

    pub unsafe fn copy_data_properties(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::CopyDataProperties, arg_count)
    }

    pub unsafe fn copy_data_properties_with_excluded_properties_on_stack(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let offset = CodeStubAssembler::times_system_pointer_size(
            (*this).assembler as *mut CodeStubAssembler,
            CodeAssembler::int_ptr_constant((*this).assembler as *mut CodeAssembler, 1),
        );
        let base = CodeAssembler::signed_word_t(
            (*this).assembler as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_sub(
                (*this).assembler as *mut CodeAssembler,
                (*args).base_reg_location(),
                offset,
            )),
        );
        let excluded_property_count = CodeAssembler::int_ptr_sub(
            (*this).assembler as *mut CodeAssembler,
            CodeAssembler::change_int32_to_int_ptr((*this).assembler as *mut CodeAssembler, (*args).reg_count()),
            CodeAssembler::int_ptr_constant((*this).assembler as *mut CodeAssembler, 1),
        );
        CodeAssembler::call_builtin_t_node_object::<Object, IntPtrT, IntPtrT, Object>(
            (*this).assembler as *mut CodeAssembler,
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode::<Object>::from_t_node_context(context),
            InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
            excluded_property_count,
            base,
        )
    }

    pub unsafe fn generator_yield_result(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let value = InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0);
        let generator = InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 1);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                (*this).assembler as *mut CodeAssembler
            )
        );
        rt::object!(
            allocate = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            allocate_done = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check whether the caller asked to skip result allocation
        // (resume_mode == NextTrySkipAlloc).
        let mode = CodeStubAssembler::load_object_field(
            (*this).assembler as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                (*this).assembler as *mut CodeAssembler,
                generator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
        CodeAssembler::goto_if(
            (*this).assembler as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                (*this).assembler as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(mode),
                TNode::<UnionHeapObject>::from_t_node_smi(CodeAssembler::smi_constant_resume_mode(
                    (*this).assembler as *mut CodeAssembler,
                    ResumeMode::NextTrySkipAlloc,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_311_VALUE.p() }),
            )),
            allocate,
            GotoHint::None,
        );
        // Skip allocation: ack handshake and return bare value.
        CodeStubAssembler::store_object_field(
            (*this).assembler as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                (*this).assembler as *mut CodeAssembler,
                generator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            CodeAssembler::smi_constant_resume_mode(
                (*this).assembler as *mut CodeAssembler,
                ResumeMode::NextAllocSkipped,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::assign(result, value);
        CodeAssembler::goto((*this).assembler as *mut CodeAssembler, allocate_done);
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, allocate);
        TypedCodeAssemblerVariable::<Object>::assign(
            result,
            CodeAssembler::call_builtin::<Object, ReadOnly<False>, Object>(
                (*this).assembler as *mut CodeAssembler,
                builtin::CreateIterResultObject,
                TNode::<Object>::from_t_node_context(context),
                value,
                CodeStubAssembler::false_constant((*this).assembler as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::goto((*this).assembler as *mut CodeAssembler, allocate_done);
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, allocate_done);
        CodeAssembler::unchecked_cast_t_node::<Object, Object>(
            (*this).assembler as *mut CodeAssembler,
            TypedCodeAssemblerVariable::<Object>::value(result),
        )
    }

    pub unsafe fn create_iter_result_object(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::CreateIterResultObject, arg_count)
    }

    pub unsafe fn create_async_from_sync_iterator(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let sync_iterator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                (*this).assembler as *mut CodeAssembler,
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
                rt::EMPTY.as_ptr(),
            ));
        TNode::from_t_node_js_any(CodeStubAssembler::create_async_from_sync_iterator(
            (*this).assembler as *mut CodeStubAssembler,
            context,
            sync_iterator,
        ))
    }

    pub unsafe fn create_js_generator_object(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::CreateGeneratorObject, arg_count)
    }

    pub unsafe fn generator_get_resume_mode(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let generator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                (*this).assembler as *mut CodeAssembler,
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
                rt::EMPTY.as_ptr(),
            ));
        let value = CodeStubAssembler::load_object_field(
            (*this).assembler as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
        value
    }

    pub unsafe fn generator_close(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let generator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                (*this).assembler as *mut CodeAssembler,
                InterpreterAssembler::load_register_from_register_list((*this).assembler, args, 0),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            (*this).assembler as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            CodeAssembler::smi_constant_i32(
                (*this).assembler as *mut CodeAssembler,
                JSGeneratorObject::GENERATOR_CLOSED,
            ),
        );
        TNode::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            (*this).assembler as *mut CodeStubAssembler,
        ))
    }

    pub unsafe fn get_import_meta_object(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        CodeStubAssembler::get_import_meta_object((*this).assembler as *mut CodeStubAssembler, context)
    }

    pub unsafe fn async_function_await(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncFunctionAwait, arg_count)
    }

    pub unsafe fn async_function_enter(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncFunctionEnter, arg_count)
    }

    pub unsafe fn async_function_reject(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncFunctionReject, arg_count)
    }

    pub unsafe fn async_function_resolve(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncFunctionResolve, arg_count)
    }

    pub unsafe fn async_generator_await(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncGeneratorAwait, arg_count)
    }

    pub unsafe fn async_generator_reject(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncGeneratorReject, arg_count)
    }

    pub unsafe fn async_generator_resolve(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncGeneratorResolve, arg_count)
    }

    pub unsafe fn async_generator_yield_with_await(
        this: *mut Self,
        args: *const RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::intrinsic_as_builtin_call(this, args, context, builtin::AsyncGeneratorYieldWithAwait, arg_count)
    }

    pub unsafe fn abort_if_arg_count_mismatch(this: *mut Self, expected: i32, actual: TNode<Word32T>) {
        rt::object!(
            match_ = CodeAssemblerLabel::construct(
                (*this).assembler as *mut CodeAssembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let comparison = CodeAssembler::word32_equal_word32_t(
            (*this).assembler as *mut CodeAssembler,
            actual,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                (*this).assembler as *mut CodeAssembler,
                expected,
            )),
        );
        CodeAssembler::goto_if(
            (*this).assembler as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(comparison),
            match_,
            GotoHint::None,
        );
        InterpreterAssembler::abort((*this).assembler, AbortReason::WrongArgumentCountForInvokeIntrinsic);
        CodeAssembler::goto((*this).assembler as *mut CodeAssembler, match_);
        CodeStubAssembler::bind((*this).assembler as *mut CodeStubAssembler, match_);
    }
}
