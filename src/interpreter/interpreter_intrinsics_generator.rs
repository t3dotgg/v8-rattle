// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-intrinsics-generator.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::copies::lib::source_location::__Cr_source_location___impl_value_86fd8;
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf_Object, TNode, Uint32T, Word32T, WordT,
    internal_MachineRepresentationOf_01265,
};
use crate::src::common::globals::goto_hint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, InterpreterAssembler_RegListNodePair};
use crate::src::interpreter::interpreter_intrinsics::intrinsics_helper_intrinsic_id;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, Union_Smi_Object_aab6};
use crate::src::zone::zone::Zone;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicsGenerator {
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub assembler_: *mut InterpreterAssembler,
}

impl IntrinsicsGenerator {
    #[inline]
    pub unsafe fn new(assembler: *mut InterpreterAssembler) -> Self {
        Self {
            isolate_: CodeAssembler::isolate(assembler as *const CodeAssembler),
            zone_: CodeAssembler::zone(assembler as *const CodeAssembler),
            assembler_: assembler,
        }
    }
}

pub unsafe fn GenerateInvokeIntrinsic(
    assembler: *mut InterpreterAssembler,
    function_id: TNode<Uint32T>,
    context: TNode<Context>,
    args: *const InterpreterAssembler_RegListNodePair,
) -> TNode<Object> {
    let mut generator = IntrinsicsGenerator::new(assembler);
    IntrinsicsGenerator::InvokeIntrinsic(&raw mut generator, function_id, context, args)
}

impl IntrinsicsGenerator {
    pub unsafe fn InvokeIntrinsic(
        this: *mut Self,
        function_id: TNode<Uint32T>,
        context: TNode<Context>,
        args: *const InterpreterAssembler_RegListNodePair,
    ) -> TNode<Object> {
        rt::local!(abort, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(abort, (*this).assembler_ as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _abort = rt::guard(abort);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, (*this).assembler_ as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            result,
            (*this).assembler_ as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(async_function_await_caught, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_function_await_caught,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_await_caught = rt::guard(async_function_await_caught);
        rt::local!(async_function_enter, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_function_enter,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_enter = rt::guard(async_function_enter);
        rt::local!(async_function_reject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_function_reject,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_reject = rt::guard(async_function_reject);
        rt::local!(async_function_resolve, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_function_resolve,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_resolve = rt::guard(async_function_resolve);
        rt::local!(async_generator_await_caught, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_generator_await_caught,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_await_caught = rt::guard(async_generator_await_caught);
        rt::local!(async_generator_reject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_generator_reject,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_reject = rt::guard(async_generator_reject);
        rt::local!(async_generator_resolve, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_generator_resolve,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_resolve = rt::guard(async_generator_resolve);
        rt::local!(async_generator_yield_with_await, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            async_generator_yield_with_await,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_yield_with_await = rt::guard(async_generator_yield_with_await);
        rt::local!(create_js_generator_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            create_js_generator_object,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_js_generator_object = rt::guard(create_js_generator_object);
        rt::local!(generator_get_resume_mode, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            generator_get_resume_mode,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generator_get_resume_mode = rt::guard(generator_get_resume_mode);
        rt::local!(generator_close, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            generator_close,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generator_close = rt::guard(generator_close);
        rt::local!(get_import_meta_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            get_import_meta_object,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _get_import_meta_object = rt::guard(get_import_meta_object);
        rt::local!(copy_data_properties, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            copy_data_properties,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _copy_data_properties = rt::guard(copy_data_properties);
        rt::local!(copy_data_properties_with_excluded_properties_on_stack, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            copy_data_properties_with_excluded_properties_on_stack,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _copy_data_properties_with_excluded_properties_on_stack =
            rt::guard(copy_data_properties_with_excluded_properties_on_stack);
        rt::local!(create_iter_result_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            create_iter_result_object,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_iter_result_object = rt::guard(create_iter_result_object);
        rt::local!(generator_yield_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            generator_yield_result,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generator_yield_result = rt::guard(generator_yield_result);
        rt::local!(create_async_from_sync_iterator, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            create_async_from_sync_iterator,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_async_from_sync_iterator = rt::guard(create_async_from_sync_iterator);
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
            intrinsics_helper_intrinsic_id::kAsyncFunctionAwait,
            intrinsics_helper_intrinsic_id::kAsyncFunctionEnter,
            intrinsics_helper_intrinsic_id::kAsyncFunctionReject,
            intrinsics_helper_intrinsic_id::kAsyncFunctionResolve,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorAwait,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorReject,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorResolve,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorYieldWithAwait,
            intrinsics_helper_intrinsic_id::kCreateJSGeneratorObject,
            intrinsics_helper_intrinsic_id::kGeneratorGetResumeMode,
            intrinsics_helper_intrinsic_id::kGeneratorClose,
            intrinsics_helper_intrinsic_id::kGetImportMetaObject,
            intrinsics_helper_intrinsic_id::kCopyDataProperties,
            intrinsics_helper_intrinsic_id::kCopyDataPropertiesWithExcludedPropertiesOnStack,
            intrinsics_helper_intrinsic_id::kCreateIterResultObject,
            intrinsics_helper_intrinsic_id::kGeneratorYieldResult,
            intrinsics_helper_intrinsic_id::kCreateAsyncFromSyncIterator,
        ];
        CodeAssembler::Switch(
            (*this).assembler_ as *mut CodeAssembler,
            function_id.to_Node_ptr(),
            abort,
            &raw mut cases as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const cases),
        );
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_function_await_caught);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionAwait(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_function_enter);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionEnter(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_function_reject);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionReject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_function_resolve);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionResolve(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_generator_await_caught);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorAwait(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_generator_reject);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorReject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_generator_resolve);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 3, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorResolve(this, args, context, 3);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, async_generator_yield_with_await);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorYieldWithAwait(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, create_js_generator_object);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::CreateJSGeneratorObject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, generator_get_resume_mode);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 1, (*args).reg_count());
        }
        let value = Self::GeneratorGetResumeMode(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, generator_close);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 1, (*args).reg_count());
        }
        let value = Self::GeneratorClose(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, get_import_meta_object);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 0, (*args).reg_count());
        }
        let value = Self::GetImportMetaObject(this, args, context, 0);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, copy_data_properties);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::CopyDataProperties(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind(
            (*this).assembler_ as *mut CodeStubAssembler,
            copy_data_properties_with_excluded_properties_on_stack,
        );
        let value = Self::CopyDataPropertiesWithExcludedPropertiesOnStack(this, args, context, -1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, create_iter_result_object);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::CreateIterResultObject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, generator_yield_result);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::GeneratorYieldResult(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, create_async_from_sync_iterator);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 1, (*args).reg_count());
        }
        let value = Self::CreateAsyncFromSyncIterator(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, abort);
        InterpreterAssembler::Abort((*this).assembler_, abort_reason::kUnexpectedFunctionIDForInvokeIntrinsic);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            result,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                (*this).assembler_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, end);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable::<Object>::value(result)
    }

    pub unsafe fn IntrinsicAsBuiltinCall(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        builtin: Builtin,
        arg_count: i32,
    ) -> TNode<Object> {
        match arg_count {
            1 => CodeAssembler::CallBuiltin::<Object>(
                (*this).assembler_ as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
            ),
            2 => CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Object, Object>(
                (*this).assembler_ as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 1),
            ),
            3 => CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Object, Object, Object>(
                (*this).assembler_ as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 1),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 2),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn CopyDataProperties(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::CopyDataProperties, arg_count)
    }

    pub unsafe fn CopyDataPropertiesWithExcludedPropertiesOnStack(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let offset = CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(
            (*this).assembler_ as *mut CodeStubAssembler,
            CodeAssembler::IntPtrConstant((*this).assembler_ as *mut CodeAssembler, 1),
        );
        let base = CodeAssembler::Signed(
            (*this).assembler_ as *mut CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                (*this).assembler_ as *mut CodeAssembler,
                (*args).base_reg_location(),
                offset,
            )),
        );
        let excluded_property_count = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssembler::ChangeInt32ToIntPtr((*this).assembler_ as *mut CodeAssembler, (*args).reg_count()),
            CodeAssembler::IntPtrConstant((*this).assembler_ as *mut CodeAssembler, 1),
        );
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, IntPtrT, IntPtrT, Object>(
            (*this).assembler_ as *mut CodeAssembler,
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode::<Object>::new_T::<Context>(context),
            InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
            excluded_property_count,
            base,
        )
    }

    pub unsafe fn GeneratorYieldResult(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let value = InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0);
        let generator = InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 1);
        rt::local!(result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            result,
            (*this).assembler_ as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(allocate, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(allocate, (*this).assembler_ as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _allocate = rt::guard(allocate);
        rt::local!(allocate_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            allocate_done,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate_done = rt::guard(allocate_done);
        // Check whether the caller asked to skip result allocation
        // (resume_mode_ == kNextTrySkipAlloc).
        let mode = CodeStubAssembler::LoadObjectField(
            (*this).assembler_ as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                (*this).assembler_ as *mut CodeAssembler,
                generator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
        );
        CodeAssembler::GotoIf(
            (*this).assembler_ as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                (*this).assembler_ as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(mode),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                    (*this).assembler_ as *mut CodeAssembler,
                    JSGeneratorObject::kNextTrySkipAlloc,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86fd8.p() }),
            )),
            allocate,
            goto_hint::kNone,
        );
        // Skip allocation: ack handshake and return bare value.
        CodeStubAssembler::StoreObjectField(
            (*this).assembler_ as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                (*this).assembler_ as *mut CodeAssembler,
                generator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                (*this).assembler_ as *mut CodeAssembler,
                JSGeneratorObject::kNextAllocSkipped,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(result, value);
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, allocate_done);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, allocate);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, ReadOnly<False>, Object>(
                (*this).assembler_ as *mut CodeAssembler,
                builtin::CreateIterResultObject,
                TNode::<Object>::new_T::<Context>(context),
                value,
                CodeStubAssembler::FalseConstant((*this).assembler_ as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, allocate_done);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, allocate_done);
        CodeAssembler::UncheckedCast::<Object, Object>(
            (*this).assembler_ as *mut CodeAssembler,
            TypedCodeAssemblerVariable::<Object>::value(result),
        )
    }

    pub unsafe fn CreateIterResultObject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::CreateIterResultObject, arg_count)
    }

    pub unsafe fn CreateAsyncFromSyncIterator(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let sync_iterator =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                (*this).assembler_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                rt::EMPTY.as_ptr(),
            ));
        TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::CreateAsyncFromSyncIterator(
            (*this).assembler_ as *mut CodeStubAssembler,
            context,
            sync_iterator,
        ))
    }

    pub unsafe fn CreateJSGeneratorObject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::CreateGeneratorObject, arg_count)
    }

    pub unsafe fn GeneratorGetResumeMode(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGeneratorObject(
            &mut CodeAssembler::Cast_T::<Object>(
                (*this).assembler_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let value = CodeStubAssembler::LoadObjectField(
            (*this).assembler_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
        );
        value
    }

    pub unsafe fn GeneratorClose(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGeneratorObject(
            &mut CodeAssembler::Cast_T::<Object>(
                (*this).assembler_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            (*this).assembler_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant((*this).assembler_ as *mut CodeAssembler, JSGeneratorObject::kGeneratorClosed),
        );
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            (*this).assembler_ as *mut CodeStubAssembler,
        ))
    }

    pub unsafe fn GetImportMetaObject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        CodeStubAssembler::GetImportMetaObject((*this).assembler_ as *mut CodeStubAssembler, context)
    }

    pub unsafe fn AsyncFunctionAwait(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionAwait, arg_count)
    }

    pub unsafe fn AsyncFunctionEnter(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionEnter, arg_count)
    }

    pub unsafe fn AsyncFunctionReject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionReject, arg_count)
    }

    pub unsafe fn AsyncFunctionResolve(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionResolve, arg_count)
    }

    pub unsafe fn AsyncGeneratorAwait(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorAwait, arg_count)
    }

    pub unsafe fn AsyncGeneratorReject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorReject, arg_count)
    }

    pub unsafe fn AsyncGeneratorResolve(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorResolve, arg_count)
    }

    pub unsafe fn AsyncGeneratorYieldWithAwait(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode<Context>,
        arg_count: i32,
    ) -> TNode<Object> {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorYieldWithAwait, arg_count)
    }

    pub unsafe fn AbortIfArgCountMismatch(this: *mut Self, expected: i32, actual: TNode<Word32T>) {
        rt::local!(match_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(match_, (*this).assembler_ as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(match_);
        let comparison = CodeAssembler::Word32Equal_TNode_Word32T(
            (*this).assembler_ as *mut CodeAssembler,
            actual,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                (*this).assembler_ as *mut CodeAssembler,
                expected,
            )),
        );
        CodeAssembler::GotoIf(
            (*this).assembler_ as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(comparison),
            match_,
            goto_hint::kNone,
        );
        InterpreterAssembler::Abort((*this).assembler_, abort_reason::kWrongArgumentCountForInvokeIntrinsic);
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, match_);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, match_);
    }
}
