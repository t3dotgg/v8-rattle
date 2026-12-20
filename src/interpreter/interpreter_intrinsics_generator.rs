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
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_1;
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_HeapObject, TNode_IntegralT, TNode_Object, TNode_Uint32T, TNode_Word32T,
    TNode_WordT,
};
use crate::src::common::globals::goto_hint;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, TypedCodeAssemblerVariable_Object};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, InterpreterAssembler_RegListNodePair};
use crate::src::interpreter::interpreter_intrinsics::intrinsics_helper_intrinsic_id;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::zone::zone::Zone;
use std::mem::offset_of;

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
    function_id: TNode_Uint32T,
    context: TNode_Context,
    args: *const InterpreterAssembler_RegListNodePair,
) -> TNode_Object {
    let mut generator = IntrinsicsGenerator::new(assembler);
    IntrinsicsGenerator::InvokeIntrinsic(&raw mut generator, function_id, context, args)
}

impl IntrinsicsGenerator {
    pub unsafe fn InvokeIntrinsic(
        this: *mut Self,
        function_id: TNode_Uint32T,
        context: TNode_Context,
        args: *const InterpreterAssembler_RegListNodePair,
    ) -> TNode_Object {
        let mut abort = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut abort,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _abort = rt::guard(&raw mut abort);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut result, (*this).assembler_ as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut async_function_await_caught = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_function_await_caught,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_await_caught = rt::guard(&raw mut async_function_await_caught);
        let mut async_function_enter = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_function_enter,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_enter = rt::guard(&raw mut async_function_enter);
        let mut async_function_reject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_function_reject,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_reject = rt::guard(&raw mut async_function_reject);
        let mut async_function_resolve = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_function_resolve,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_function_resolve = rt::guard(&raw mut async_function_resolve);
        let mut async_generator_await_caught = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_generator_await_caught,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_await_caught = rt::guard(&raw mut async_generator_await_caught);
        let mut async_generator_reject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_generator_reject,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_reject = rt::guard(&raw mut async_generator_reject);
        let mut async_generator_resolve = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_generator_resolve,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_resolve = rt::guard(&raw mut async_generator_resolve);
        let mut async_generator_yield_with_await = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut async_generator_yield_with_await,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _async_generator_yield_with_await = rt::guard(&raw mut async_generator_yield_with_await);
        let mut create_js_generator_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut create_js_generator_object,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_js_generator_object = rt::guard(&raw mut create_js_generator_object);
        let mut generator_get_resume_mode = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generator_get_resume_mode,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generator_get_resume_mode = rt::guard(&raw mut generator_get_resume_mode);
        let mut generator_close = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generator_close,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generator_close = rt::guard(&raw mut generator_close);
        let mut get_import_meta_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut get_import_meta_object,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _get_import_meta_object = rt::guard(&raw mut get_import_meta_object);
        let mut copy_data_properties = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut copy_data_properties,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _copy_data_properties = rt::guard(&raw mut copy_data_properties);
        let mut copy_data_properties_with_excluded_properties_on_stack = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut copy_data_properties_with_excluded_properties_on_stack,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _copy_data_properties_with_excluded_properties_on_stack =
            rt::guard(&raw mut copy_data_properties_with_excluded_properties_on_stack);
        let mut create_iter_result_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut create_iter_result_object,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_iter_result_object = rt::guard(&raw mut create_iter_result_object);
        let mut generator_yield_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut generator_yield_result,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _generator_yield_result = rt::guard(&raw mut generator_yield_result);
        let mut create_async_from_sync_iterator = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut create_async_from_sync_iterator,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_async_from_sync_iterator = rt::guard(&raw mut create_async_from_sync_iterator);
        let mut labels: [*mut CodeAssemblerLabel; 17] = [
            &raw mut async_function_await_caught,
            &raw mut async_function_enter,
            &raw mut async_function_reject,
            &raw mut async_function_resolve,
            &raw mut async_generator_await_caught,
            &raw mut async_generator_reject,
            &raw mut async_generator_resolve,
            &raw mut async_generator_yield_with_await,
            &raw mut create_js_generator_object,
            &raw mut generator_get_resume_mode,
            &raw mut generator_close,
            &raw mut get_import_meta_object,
            &raw mut copy_data_properties,
            &raw mut copy_data_properties_with_excluded_properties_on_stack,
            &raw mut create_iter_result_object,
            &raw mut generator_yield_result,
            &raw mut create_async_from_sync_iterator,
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
            &raw mut abort,
            &raw mut cases as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 17]>(),
        );
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_function_await_caught);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionAwait(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_function_enter);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionEnter(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_function_reject);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionReject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_function_resolve);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncFunctionResolve(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_generator_await_caught);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorAwait(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_generator_reject);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorReject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut async_generator_resolve);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 3, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorResolve(this, args, context, 3);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind(
            (*this).assembler_ as *mut CodeStubAssembler,
            &raw mut async_generator_yield_with_await,
        );
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::AsyncGeneratorYieldWithAwait(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut create_js_generator_object);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::CreateJSGeneratorObject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut generator_get_resume_mode);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 1, (*args).reg_count());
        }
        let value = Self::GeneratorGetResumeMode(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut generator_close);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 1, (*args).reg_count());
        }
        let value = Self::GeneratorClose(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut get_import_meta_object);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 0, (*args).reg_count());
        }
        let value = Self::GetImportMetaObject(this, args, context, 0);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut copy_data_properties);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::CopyDataProperties(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind(
            (*this).assembler_ as *mut CodeStubAssembler,
            &raw mut copy_data_properties_with_excluded_properties_on_stack,
        );
        let value = Self::CopyDataPropertiesWithExcludedPropertiesOnStack(this, args, context, -1);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut create_iter_result_object);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::CreateIterResultObject(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut generator_yield_result);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 2, (*args).reg_count());
        }
        let value = Self::GeneratorYieldResult(this, args, context, 2);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut create_async_from_sync_iterator);
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfArgCountMismatch(this, 1, (*args).reg_count());
        }
        let value = Self::CreateAsyncFromSyncIterator(this, args, context, 1);
        if value.to_bool() {
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
            CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut abort);
        InterpreterAssembler::Abort((*this).assembler_, abort_reason::kUnexpectedFunctionIDForInvokeIntrinsic);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut result,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                (*this).assembler_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut end);
        TypedCodeAssemblerVariable_Object::value(&raw const result)
    }

    pub unsafe fn IntrinsicAsBuiltinCall(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        builtin: Builtin,
        arg_count: i32,
    ) -> TNode_Object {
        match arg_count {
            1 => CodeAssembler::CallBuiltin_Object_TNode_Object(
                (*this).assembler_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
            ),
            2 => CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                (*this).assembler_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 1),
            ),
            3 => CodeAssembler::CallBuiltin_Object_c29c(
                (*this).assembler_ as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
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
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::CopyDataProperties, arg_count)
    }

    pub unsafe fn CopyDataPropertiesWithExcludedPropertiesOnStack(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        let offset = CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(
            (*this).assembler_ as *mut CodeStubAssembler,
            CodeAssembler::IntPtrConstant((*this).assembler_ as *mut CodeAssembler, 1),
        );
        let base = CodeAssembler::Signed(
            (*this).assembler_ as *mut CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrSub_TNode_IntPtrT(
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
        CodeAssembler::CallBuiltin_Object_2637(
            (*this).assembler_ as *mut CodeAssembler,
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode_Object::new_Context(context),
            InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
            excluded_property_count,
            base,
        )
    }

    pub unsafe fn GeneratorYieldResult(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        let value = InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0);
        let generator = InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 1);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut result, (*this).assembler_ as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut allocate = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocate,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate = rt::guard(&raw mut allocate);
        let mut allocate_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocate_done,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate_done = rt::guard(&raw mut allocate_done);
        // Check whether the caller asked to skip result allocation
        // (resume_mode_ == kNextTrySkipAlloc).
        let mode = CodeStubAssembler::LoadObjectField(
            (*this).assembler_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                (*this).assembler_ as *mut CodeAssembler,
                generator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
        );
        CodeAssembler::GotoIf(
            (*this).assembler_ as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                (*this).assembler_ as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(mode),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_ResumeMode(
                    (*this).assembler_ as *mut CodeAssembler,
                    JSGeneratorObject::kNextTrySkipAlloc,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86fd8.p() }),
            )),
            &raw mut allocate,
            goto_hint::kNone,
        );
        // Skip allocation: ack handshake and return bare value.
        CodeStubAssembler::StoreObjectField(
            (*this).assembler_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                (*this).assembler_ as *mut CodeAssembler,
                generator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::SmiConstant_ResumeMode(
                (*this).assembler_ as *mut CodeAssembler,
                JSGeneratorObject::kNextAllocSkipped,
            ),
        );
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut result, value);
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut allocate_done);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut allocate);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut result,
            CodeAssembler::CallBuiltin_Object_9834(
                (*this).assembler_ as *mut CodeAssembler,
                builtin::CreateIterResultObject,
                TNode_Object::new_Context(context),
                value,
                CodeStubAssembler::FalseConstant((*this).assembler_ as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut allocate_done);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut allocate_done);
        CodeAssembler::UncheckedCast_Object_Object(
            (*this).assembler_ as *mut CodeAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const result),
        )
    }

    pub unsafe fn CreateIterResultObject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::CreateIterResultObject, arg_count)
    }

    pub unsafe fn CreateAsyncFromSyncIterator(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        let sync_iterator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            (*this).assembler_ as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
            rt::EMPTY.as_ptr(),
        ));
        TNode_Object::new_JSAny(CodeStubAssembler::CreateAsyncFromSyncIterator(
            (*this).assembler_ as *mut CodeStubAssembler,
            context,
            sync_iterator,
        ))
    }

    pub unsafe fn CreateJSGeneratorObject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::CreateGeneratorObject, arg_count)
    }

    pub unsafe fn GeneratorGetResumeMode(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
            &mut CodeAssembler::Cast_Object(
                (*this).assembler_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let value = CodeStubAssembler::LoadObjectField(
            (*this).assembler_ as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(generator),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
        );
        value
    }

    pub unsafe fn GeneratorClose(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
            &mut CodeAssembler::Cast_Object(
                (*this).assembler_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterFromRegisterList((*this).assembler_, args, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            (*this).assembler_ as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant((*this).assembler_ as *mut CodeAssembler, JSGeneratorObject::kGeneratorClosed),
        );
        TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
            (*this).assembler_ as *mut CodeStubAssembler,
        ))
    }

    pub unsafe fn GetImportMetaObject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        CodeStubAssembler::GetImportMetaObject((*this).assembler_ as *mut CodeStubAssembler, context)
    }

    pub unsafe fn AsyncFunctionAwait(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionAwait, arg_count)
    }

    pub unsafe fn AsyncFunctionEnter(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionEnter, arg_count)
    }

    pub unsafe fn AsyncFunctionReject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionReject, arg_count)
    }

    pub unsafe fn AsyncFunctionResolve(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncFunctionResolve, arg_count)
    }

    pub unsafe fn AsyncGeneratorAwait(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorAwait, arg_count)
    }

    pub unsafe fn AsyncGeneratorReject(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorReject, arg_count)
    }

    pub unsafe fn AsyncGeneratorResolve(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorResolve, arg_count)
    }

    pub unsafe fn AsyncGeneratorYieldWithAwait(
        this: *mut Self,
        args: *const InterpreterAssembler_RegListNodePair,
        context: TNode_Context,
        arg_count: i32,
    ) -> TNode_Object {
        Self::IntrinsicAsBuiltinCall(this, args, context, builtin::AsyncGeneratorYieldWithAwait, arg_count)
    }

    pub unsafe fn AbortIfArgCountMismatch(this: *mut Self, expected: i32, actual: TNode_Word32T) {
        let mut match_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut match_,
            (*this).assembler_ as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _match = rt::guard(&raw mut match_);
        let comparison = CodeAssembler::Word32Equal_TNode_Word32T(
            (*this).assembler_ as *mut CodeAssembler,
            actual,
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant((*this).assembler_ as *mut CodeAssembler, expected)),
        );
        CodeAssembler::GotoIf(
            (*this).assembler_ as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(comparison),
            &raw mut match_,
            goto_hint::kNone,
        );
        InterpreterAssembler::Abort((*this).assembler_, abort_reason::kWrongArgumentCountForInvokeIntrinsic);
        CodeAssembler::Goto((*this).assembler_ as *mut CodeAssembler, &raw mut match_);
        CodeStubAssembler::Bind((*this).assembler_ as *mut CodeStubAssembler, &raw mut match_);
    }
}
