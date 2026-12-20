// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-microtask-queue-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::{PromiseHookType, promise_hook_type};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_GlobalQueueMicrotask_InterfaceDescriptor, Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_73995;
use crate::src::builtins::copies::lib::__utility::pair::{
    __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8,
    make_pair_MachineType_0d3f, make_pair_MachineType_TNode_IntPtrT, make_pair_MachineType_TNode_Microtask_ref,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_01309, __Cr_source_location___impl_value_4692e,
    __Cr_source_location___impl_value_5459c, __Cr_source_location___impl_value_9d4ed,
    __Cr_source_location___impl_value_a3fc9, __Cr_source_location___impl_value_ac563,
    __Cr_source_location___impl_value_d07cc,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_CallableTask, TNode_JSReceiver, TNode_Microtask, TNode_Union_TheHole_JSMessageObject,
};
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_1;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    EnqueueMicrotaskDescriptor, EnqueueMicrotaskDescriptor_ParameterIndices, RunMicrotasksDescriptor,
    RunMicrotasksDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_HeapObject, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_MaybeObject,
    TNode_Object, TNode_RawPtrT, TNode_Uint32T, TNode_WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable_Object,
};
use crate::src::copies::lib::__optional::optional::{optional_MachineType, optional_TNode_Object};
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::execution::microtask_queue::{
    MicrotaskQueue_kCapacityOffset, MicrotaskQueue_kFinishedMicrotaskCountOffset, MicrotaskQueue_kRingBufferOffset,
    MicrotaskQueue_kSizeOffset, MicrotaskQueue_kStartOffset,
};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::instance_type::{
    ASYNC_RESUME_TASK_TYPE, CALLABLE_TASK_TYPE, CALLBACK_TASK_TYPE, PROMISE_FULFILL_REACTION_JOB_TASK_TYPE,
    PROMISE_REJECT_REACTION_JOB_TASK_TYPE, PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE,
};
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::microtask::{AsyncResumeTask, CallableTask, CallbackTask, Microtask, ObjectTraits_AsyncResumeTask};
use crate::src::objects::promise::{PromiseCapability, PromiseReactionJobTask, PromiseResolveThenableJobTask};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::cppheap_pointer_tag::kMicrotaskQueueTag;
use crate::src::utils::detachable_vector::DetachableVectorBase_kSizeOffset;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl MicrotaskQueueBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GetMicrotaskQueue(this: *mut Self, native_context: TNode_Context) -> TNode_RawPtrT {
        CodeStubAssembler::LoadCppHeapPointerFromObject(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Context(native_context),
            NativeContext::kMicrotaskQueueOffset as i32,
            kMicrotaskQueueTag,
        )
    }

    pub unsafe fn GetMicrotaskRingBuffer(this: *mut Self, microtask_queue: TNode_RawPtrT) -> TNode_RawPtrT {
        CodeAssembler::Load_RawPtrT_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            microtask_queue.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kRingBufferOffset.p() as isize,
            )),
        )
    }

    pub unsafe fn GetMicrotaskQueueCapacity(this: *mut Self, microtask_queue: TNode_RawPtrT) -> TNode_IntPtrT {
        CodeAssembler::Load_IntPtrT_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            microtask_queue.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kCapacityOffset.p() as isize,
            )),
        )
    }

    pub unsafe fn GetMicrotaskQueueSize(this: *mut Self, microtask_queue: TNode_RawPtrT) -> TNode_IntPtrT {
        CodeAssembler::Load_IntPtrT_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            microtask_queue.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kSizeOffset.p() as isize,
            )),
        )
    }

    pub unsafe fn SetMicrotaskQueueSize(this: *mut Self, microtask_queue: TNode_RawPtrT, new_size: TNode_IntPtrT) {
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kSizeOffset.p() as isize,
            )
            .to_Node_ptr(),
            new_size.to_Node_ptr(),
        );
    }

    pub unsafe fn GetMicrotaskQueueStart(this: *mut Self, microtask_queue: TNode_RawPtrT) -> TNode_IntPtrT {
        CodeAssembler::Load_IntPtrT_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            microtask_queue.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kStartOffset.p() as isize,
            )),
        )
    }

    pub unsafe fn SetMicrotaskQueueStart(this: *mut Self, microtask_queue: TNode_RawPtrT, new_start: TNode_IntPtrT) {
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kStartOffset.p() as isize,
            )
            .to_Node_ptr(),
            new_start.to_Node_ptr(),
        );
    }

    pub unsafe fn CalculateRingBufferOffset(
        this: *mut Self,
        capacity: TNode_IntPtrT,
        start: TNode_IntPtrT,
        index: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
        CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(
            this as *mut CodeStubAssembler,
            CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, start, index),
                CodeAssembler::IntPtrSub_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    capacity,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                ),
            ),
        )
    }

    pub unsafe fn CalculateRingBufferStartOffsetWithoutCapacityMask(
        this: *mut Self,
        start: TNode_IntPtrT,
    ) -> TNode_IntPtrT {
        CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(this as *mut CodeStubAssembler, start)
    }

    pub unsafe fn PrepareForContext(
        this: *mut Self,
        native_context: TNode_Context,
        baseline_entered_context_count: TNode_IntPtrT,
        bailout: *mut CodeAssemblerLabel,
    ) {
        // Skip the microtask execution if the associated context is shutdown.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_RawPtrT(Self::GetMicrotaskQueue(this, native_context)),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            bailout,
            goto_hint::kNone,
        );
        rt::local!(done_context, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done_context,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_context = rt::guard(done_context);
        let last_entered_context = CodeAssembler::LoadFullTagged(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kLastEnteredContext,
            )
            .to_Node_ptr(),
        );
        // Fast path: if the context is already active, we don't need to do anything.
        // This optimization is described in the beginning of
        // MicrotaskQueue::RunMicrotasks().
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Context(native_context),
                TNode_0ae0::new_Object(last_entered_context),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9d4ed.p() }),
            )),
            done_context,
            goto_hint::kNone,
        );
        // Slow path: context switch required.
        // Rewind to the baseline before entering the new context.
        Self::RewindEnteredContext(this, baseline_entered_context_count);
        Self::EnterContext(this, native_context);
        Self::SetCurrentContext(this, native_context);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done_context);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_context);
    }

    pub unsafe fn SetupContinuationPreservedEmbedderData(this: *mut Self, microtask: TNode_Microtask) {
        let continuation_preserved_embedder_data = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Microtask(microtask),
            offset_of!(Microtask, continuation_preserved_embedder_data_) as i32,
        );
        rt::local!(continuation_preserved_data_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            continuation_preserved_data_done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _continuation_preserved_data_done = rt::guard(continuation_preserved_data_done);
        // The isolate's continuation preserved embedder data is cleared at the start
        // of RunMicrotasks and after each microtask, so it only needs to be set if
        // it's not undefined.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                continuation_preserved_embedder_data,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5459c.p() }),
            )),
            continuation_preserved_data_done,
            goto_hint::kNone,
        );
        CodeStubAssembler::SetContinuationPreservedEmbedderData(
            this as *mut CodeStubAssembler,
            continuation_preserved_embedder_data,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, continuation_preserved_data_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, continuation_preserved_data_done);
    }

    pub unsafe fn ClearContinuationPreservedEmbedderData(this: *mut Self) {
        CodeStubAssembler::SetContinuationPreservedEmbedderData(
            this as *mut CodeStubAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
    }

    pub unsafe fn RunSingleMicrotask(
        this: *mut Self,
        current_context: TNode_Context,
        baseline_entered_context_count: TNode_IntPtrT,
        microtask: TNode_Microtask,
    ) {
        CodeAssembler::StoreRoot(
            &raw mut (*this).base.base_CodeAssembler,
            root_index::kCurrentMicrotask,
            TNode_Object::new_Microtask(microtask),
        );
        Self::SetupContinuationPreservedEmbedderData(this, microtask);
        let microtask_map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_Microtask(microtask));
        let microtask_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, microtask_map);
        rt::local!(is_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_callable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_callable = rt::guard(is_callable);
        rt::local!(is_callback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_callback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_callback = rt::guard(is_callback);
        rt::local!(is_promise_fulfill_reaction_job, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_promise_fulfill_reaction_job,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_promise_fulfill_reaction_job = rt::guard(is_promise_fulfill_reaction_job);
        rt::local!(is_promise_reject_reaction_job, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_promise_reject_reaction_job,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_promise_reject_reaction_job = rt::guard(is_promise_reject_reaction_job);
        rt::local!(is_promise_resolve_thenable_job, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_promise_resolve_thenable_job,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_promise_resolve_thenable_job = rt::guard(is_promise_resolve_thenable_job);
        rt::local!(is_async_resume, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_async_resume,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_async_resume = rt::guard(is_async_resume);
        rt::local!(is_unreachable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_unreachable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _is_unreachable = rt::guard(is_unreachable);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        let mut case_values: [i32; 6] = [
            CALLABLE_TASK_TYPE as i32,
            CALLBACK_TASK_TYPE as i32,
            PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
            PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
            PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
            ASYNC_RESUME_TASK_TYPE as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [
            is_callable,
            is_callback,
            is_promise_fulfill_reaction_job,
            is_promise_reject_reaction_job,
            is_promise_resolve_thenable_job,
            is_async_resume,
        ];
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            microtask_type.to_Node_ptr(),
            is_unreachable,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 6]>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_callable);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::LoadObjectField_NativeContext(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(CallableTask, context_) as i32,
            );
            Self::PrepareForContext(
                this,
                TNode_Context::new_NativeContext(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let callable = CodeStubAssembler::LoadObjectField_JSReceiver(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(CallableTask, callable_) as i32,
            );
            rt::local!(var_exception, TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(var_exception, &raw mut (*this).base.base_CodeAssembler);
            let _var_exception = rt::guard(var_exception);
            rt::local!(if_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_exception,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_exception = rt::guard(if_exception);
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception,
                    var_exception,
                );
                let _handler = rt::guard(handler);
                CodeStubAssembler::Call_JSReceiver(
                    this as *mut CodeStubAssembler,
                    TNode_Context::new_NativeContext(microtask_context),
                    callable,
                    TNode_JSAny::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
            Self::ClearContinuationPreservedEmbedderData(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReportMessageFromMicrotask,
                TNode_Object::new_NativeContext(microtask_context),
                TypedCodeAssemblerVariable_Object::value(var_exception),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_callback);
        let microtask_callback = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Microtask(microtask),
            offset_of!(CallbackTask, callback_) as i32,
        );
        let microtask_data = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_Microtask(microtask),
            offset_of!(CallbackTask, data_) as i32,
        );
        // For C++ microtasks we can use an arbitrary context, but
        // setting it to NoContext currently breaks things on Blink side.
        // Therefore we use the current context.
        let microtask_context = current_context;
        // Don't create a try-catch block around this call because this function
        // is guaranteed to throw only termination exception which would anyway
        // bubble up to Execution::TryRunMicrotasks() to shut it down.
        CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kRunMicrotaskCallback,
            TNode_Object::new_Context(microtask_context),
            microtask_callback,
            microtask_data,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_promise_resolve_thenable_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::LoadNativeContext(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Context(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Microtask(microtask),
                    offset_of!(PromiseResolveThenableJobTask, context_) as i32,
                ),
            );
            Self::PrepareForContext(
                this,
                TNode_Context::new_NativeContext(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let promise_to_resolve = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, promise_to_resolve_) as i32,
            );
            let then = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, then_) as i32,
            );
            let thenable = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, thenable_) as i32,
            );
            Self::RunAllPromiseHooks(
                this,
                promise_hook_type::kBefore,
                TNode_Context::new_NativeContext(microtask_context),
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    promise_to_resolve,
                    rt::EMPTY.as_ptr(),
                )),
            );
            rt::local!(var_exception, TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(var_exception, &raw mut (*this).base.base_CodeAssembler);
            let _var_exception_2 = rt::guard(var_exception);
            rt::local!(if_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_exception,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_exception_2 = rt::guard(if_exception);
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception,
                    var_exception,
                );
                let _handler_2 = rt::guard(handler);
                rt::local!(if_slow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_slow = rt::guard(if_slow);
                rt::local!(call_after_hooks, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    call_after_hooks,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _call_after_hooks = rt::guard(call_after_hooks);
                TorqueGeneratedExportedMacrosAssembler::PromiseResolveThenableJobFast(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(microtask_context),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSPromise_JSPromise(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        promise_to_resolve,
                        rt::EMPTY.as_ptr(),
                    )),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            thenable,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        then,
                        rt::EMPTY.as_ptr(),
                    )),
                    if_slow,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_after_hooks);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_slow);
                CodeAssembler::CallBuiltin_Object_c29c(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::PromiseResolveThenableJob,
                    TNode_Object::new_NativeContext(microtask_context),
                    promise_to_resolve,
                    thenable,
                    then,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_after_hooks);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_after_hooks);
            }
            Self::RunAllPromiseHooks(
                this,
                promise_hook_type::kAfter,
                TNode_Context::new_NativeContext(microtask_context),
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    promise_to_resolve,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
            Self::ClearContinuationPreservedEmbedderData(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReportMessageFromMicrotask,
                TNode_Object::new_NativeContext(microtask_context),
                TypedCodeAssemblerVariable_Object::value(var_exception),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_promise_fulfill_reaction_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::LoadNativeContext(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Context(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Microtask(microtask),
                    offset_of!(PromiseReactionJobTask, context_) as i32,
                ),
            );
            Self::PrepareForContext(
                this,
                TNode_Context::new_NativeContext(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let argument = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseReactionJobTask, argument_) as i32,
            );
            let job_handler = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseReactionJobTask, handler_) as i32,
            );
            let promise_or_capability =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_Microtask(microtask),
                        offset_of!(PromiseReactionJobTask, promise_or_capability_) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // Run the promise before/debug hook if enabled.
            Self::RunAllPromiseHooks(
                this,
                promise_hook_type::kBefore,
                TNode_Context::new_NativeContext(microtask_context),
                promise_or_capability,
            );
            rt::local!(var_exception, TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(var_exception, &raw mut (*this).base.base_CodeAssembler);
            let _var_exception_3 = rt::guard(var_exception);
            rt::local!(if_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_exception,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_exception_3 = rt::guard(if_exception);
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception,
                    var_exception,
                );
                let _handler_3 = rt::guard(handler);
                rt::local!(if_slow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_slow_2 = rt::guard(if_slow);
                rt::local!(call_after_hooks, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    call_after_hooks,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _call_after_hooks_2 = rt::guard(call_after_hooks);
                TorqueGeneratedExportedMacrosAssembler::PromiseFulfillReactionJobInline(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(microtask_context),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        argument,
                        rt::EMPTY.as_ptr(),
                    )),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        job_handler,
                        rt::EMPTY.as_ptr(),
                    )),
                    promise_or_capability,
                    if_slow,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_after_hooks);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_slow);
                CodeAssembler::CallBuiltin_Object_ab9d(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::PromiseFulfillReactionJob,
                    TNode_Object::new_NativeContext(microtask_context),
                    argument,
                    job_handler,
                    promise_or_capability,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_after_hooks);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_after_hooks);
            }
            // Run the promise after/debug hook if enabled.
            Self::RunAllPromiseHooks(
                this,
                promise_hook_type::kAfter,
                TNode_Context::new_NativeContext(microtask_context),
                promise_or_capability,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
            Self::ClearContinuationPreservedEmbedderData(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReportMessageFromMicrotask,
                TNode_Object::new_NativeContext(microtask_context),
                TypedCodeAssemblerVariable_Object::value(var_exception),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_promise_reject_reaction_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::LoadNativeContext(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Context(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_Microtask(microtask),
                    offset_of!(PromiseReactionJobTask, context_) as i32,
                ),
            );
            Self::PrepareForContext(
                this,
                TNode_Context::new_NativeContext(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let argument = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseReactionJobTask, argument_) as i32,
            );
            let job_handler = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                offset_of!(PromiseReactionJobTask, handler_) as i32,
            );
            let promise_or_capability =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_Microtask(microtask),
                        offset_of!(PromiseReactionJobTask, promise_or_capability_) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // Run the promise before/debug hook if enabled.
            Self::RunAllPromiseHooks(
                this,
                promise_hook_type::kBefore,
                TNode_Context::new_NativeContext(microtask_context),
                promise_or_capability,
            );
            rt::local!(var_exception, TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(var_exception, &raw mut (*this).base.base_CodeAssembler);
            let _var_exception_4 = rt::guard(var_exception);
            rt::local!(if_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_exception,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_exception_4 = rt::guard(if_exception);
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception,
                    var_exception,
                );
                let _handler_4 = rt::guard(handler);
                rt::local!(if_slow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_slow_3 = rt::guard(if_slow);
                rt::local!(call_after_hooks, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    call_after_hooks,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _call_after_hooks_3 = rt::guard(call_after_hooks);
                TorqueGeneratedExportedMacrosAssembler::PromiseRejectReactionJobInline(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(microtask_context),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        argument,
                        rt::EMPTY.as_ptr(),
                    )),
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        job_handler,
                        rt::EMPTY.as_ptr(),
                    )),
                    promise_or_capability,
                    if_slow,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_after_hooks);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_slow);
                CodeAssembler::CallBuiltin_Object_ab9d(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::PromiseRejectReactionJob,
                    TNode_Object::new_NativeContext(microtask_context),
                    argument,
                    job_handler,
                    promise_or_capability,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_after_hooks);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_after_hooks);
            }
            // Run the promise after/debug hook if enabled.
            Self::RunAllPromiseHooks(
                this,
                promise_hook_type::kAfter,
                TNode_Context::new_NativeContext(microtask_context),
                promise_or_capability,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
            Self::ClearContinuationPreservedEmbedderData(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReportMessageFromMicrotask,
                TNode_Object::new_NativeContext(microtask_context),
                TypedCodeAssemblerVariable_Object::value(var_exception),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_async_resume);
        {
            // Specialized handler for resuming async generators/functions when the
            // awaited/yielded value is a non-thenable.  Avoids closure allocation
            // and indirect Call dispatch.
            let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_Microtask(microtask),
                        ObjectTraits_AsyncResumeTask::kGeneratorOffset,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let value = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                ObjectTraits_AsyncResumeTask::kValueOffset,
            );
            let microtask_context = CodeStubAssembler::GetCreationContextUnchecked(
                this as *mut CodeStubAssembler,
                TNode_JSReceiver::new_JSGeneratorObject(generator),
            );
            Self::PrepareForContext(
                this,
                TNode_Context::new_NativeContext(microtask_context),
                baseline_entered_context_count,
                done,
            );
            rt::local!(var_exception, TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(var_exception, &raw mut (*this).base.base_CodeAssembler);
            let _var_exception_5 = rt::guard(var_exception);
            rt::local!(if_exception, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_exception,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_exception_5 = rt::guard(if_exception);
            rt::local!(kind_async_function_await, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                kind_async_function_await,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _kind_async_function_await = rt::guard(kind_async_function_await);
            let kind = CodeStubAssembler::LoadObjectField_Smi(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_Microtask(microtask),
                ObjectTraits_AsyncResumeTask::kKindOffset,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    kind,
                    CodeAssembler::SmiConstant_Kind(
                        &raw mut (*this).base.base_CodeAssembler,
                        AsyncResumeTask::kAsyncFunctionAwait,
                    ),
                )),
                kind_async_function_await,
                goto_hint::kNone,
            );
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception,
                    var_exception,
                );
                let _handler_5 = rt::guard(handler);
                // 1. SetGeneratorNotAwaiting
                CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSGeneratorObject(generator),
                    offset_of!(JSAsyncGeneratorObject, is_awaiting_) as i32,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                );
                // 2. AsyncGeneratorResolve(generator, value, false)
                CodeAssembler::CallBuiltin_Object_9df8(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::AsyncGeneratorResolve,
                    TNode_Object::new_NativeContext(microtask_context),
                    generator,
                    value,
                    CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler),
                );
                // 3. AsyncGeneratorResumeNext(generator)
                CodeAssembler::CallBuiltin_Object_TNode_JSGeneratorObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::AsyncGeneratorResumeNext,
                    TNode_Object::new_NativeContext(microtask_context),
                    generator,
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, kind_async_function_await);
            {
                rt::local!(var_resume_exception, TypedCodeAssemblerVariable_Object);
                TypedCodeAssemblerVariable_Object::ctor(var_resume_exception, &raw mut (*this).base.base_CodeAssembler);
                let _var_resume_exception = rt::guard(var_resume_exception);
                rt::local!(if_resume_exception, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_resume_exception,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_resume_exception = rt::guard(if_resume_exception);
                CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSGeneratorObject(generator),
                    offset_of!(JSGeneratorObject, resume_mode_) as i32,
                    CodeAssembler::SmiConstant_ResumeMode(
                        &raw mut (*this).base.base_CodeAssembler,
                        JSGeneratorObject::kNext,
                    ),
                );
                {
                    rt::local!(resume_handler, ScopedExceptionHandler);
                    ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                        resume_handler,
                        &raw mut (*this).base.base_CodeAssembler,
                        if_resume_exception,
                        var_resume_exception,
                    );
                    let _resume_handler = rt::guard(resume_handler);
                    CodeAssembler::CallBuiltin_Object_adda(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::ResumeGeneratorTrampoline,
                        TNode_Object::new_NativeContext(microtask_context),
                        value,
                        generator,
                    );
                }
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_resume_exception);
                // Clear the pending message since the exception is converted into a
                // promise rejection rather than propagating as an uncaught exception.
                CodeStubAssembler::SetPendingMessage(
                    this as *mut CodeStubAssembler,
                    TNode_Union_TheHole_JSMessageObject::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
                CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSGeneratorObject(generator),
                    offset_of!(JSGeneratorObject, continuation_) as i32,
                    CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JSGeneratorObject::kGeneratorClosed,
                    ),
                );
                CodeAssembler::CallBuiltin_Object_fb4d(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::AsyncFunctionReject,
                    TNode_Object::new_NativeContext(microtask_context),
                    generator,
                    TypedCodeAssemblerVariable_Object::value(var_resume_exception),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
            Self::ClearContinuationPreservedEmbedderData(this);
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReportMessageFromMicrotask,
                TNode_Object::new_NativeContext(microtask_context),
                TypedCodeAssemblerVariable_Object::value(var_exception),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_unreachable);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        Self::ClearContinuationPreservedEmbedderData(this);
    }

    pub unsafe fn IncrementFinishedMicrotaskCount(this: *mut Self, microtask_queue: TNode_RawPtrT) {
        let count = CodeAssembler::Load_IntPtrT_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            microtask_queue.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kFinishedMicrotaskCountOffset.p() as isize,
            )),
        );
        let new_count = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            count,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                *MicrotaskQueue_kFinishedMicrotaskCountOffset.p() as isize,
            )
            .to_Node_ptr(),
            new_count.to_Node_ptr(),
        );
    }

    pub unsafe fn GetCurrentContext(this: *mut Self) -> TNode_Context {
        // TODO(delphick): Add a checked cast. For now this is not possible as context
        // can actually be Tagged<Smi>(0).
        TNode_Context::UncheckedCast(
            CodeAssembler::LoadFullTagged(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IsolateField(&raw mut (*this).base.base_CodeAssembler, isolate_field_id::kContext)
                    .to_Node_ptr(),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn SetCurrentContext(this: *mut Self, context: TNode_Context) {
        CodeAssembler::StoreFullTaggedNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_RawPtrT::new_ExternalReference(CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kContext,
            )),
            TNode_Object::new_Context(context),
        );
    }

    pub unsafe fn GetEnteredContextCount(this: *mut Self) -> TNode_IntPtrT {
        CodeAssembler::Load_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kEnteredContextCount,
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn EnterContext(this: *mut Self, native_context: TNode_Context) {
        let hsi = CodeAssembler::ReinterpretCast_RawPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kHandleScopeImplementer,
            )
            .to_Node_ptr(),
        );
        let size_offset = CodeAssembler::IntPtrConstant(
            &raw mut (*this).base.base_CodeAssembler,
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kSizeOffset.p()) as isize,
        );
        let capacity = CodeAssembler::Load_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kEnteredContextCapacity,
            )
            .to_Node_ptr(),
        );
        let size = CodeAssembler::Load_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kEnteredContextCount,
            )
            .to_Node_ptr(),
        );
        rt::local!(if_append, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_append, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_append = rt::guard(if_append);
        rt::local!(if_grow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_grow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_grow = rt::guard(if_grow);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(size),
                TNode_WordT::new_IntPtrT(capacity),
            )),
            if_grow,
            if_append,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_append);
        let data = CodeAssembler::Load_RawPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kEnteredContextData,
            )
            .to_Node_ptr(),
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            data,
            CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(this as *mut CodeStubAssembler, size),
            TNode_Object::new_Context(native_context),
        );
        let new_size = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            size,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            hsi.to_Node_ptr(),
            size_offset.to_Node_ptr(),
            new_size.to_Node_ptr(),
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_RawPtrT::new_ExternalReference(CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kLastEnteredContext,
            )),
            TNode_Object::new_Context(native_context),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_grow);
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::call_enter_context_function(),
        );
        CodeAssembler::CallCFunction_f659(
            &raw mut (*this).base.base_CodeAssembler,
            function.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::Int32()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                hsi,
            ),
            make_pair_MachineType_TNode_IntPtrT(
                MachineType::Pointer(),
                CodeAssembler::BitcastTaggedToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Object::new_Context(native_context),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    pub unsafe fn RewindEnteredContext(this: *mut Self, saved_entered_context_count: TNode_IntPtrT) {
        let hsi = CodeAssembler::ReinterpretCast_RawPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kHandleScopeImplementer,
            )
            .to_Node_ptr(),
        );
        let size_offset = CodeAssembler::IntPtrConstant(
            &raw mut (*this).base.base_CodeAssembler,
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kSizeOffset.p()) as isize,
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            hsi.to_Node_ptr(),
            size_offset.to_Node_ptr(),
            saved_entered_context_count.to_Node_ptr(),
        );
        rt::local!(if_empty, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_empty, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_empty = rt::guard(if_empty);
        rt::local!(if_not_empty, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_empty,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_empty = rt::guard(if_not_empty);
        rt::local!(done_rewind, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done_rewind,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_rewind = rt::guard(done_rewind);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(saved_entered_context_count),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            if_empty,
            if_not_empty,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_empty);
        CodeAssembler::StoreFullTaggedNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_RawPtrT::new_ExternalReference(CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kLastEnteredContext,
            )),
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done_rewind);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_empty);
        let data = CodeAssembler::Load_RawPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kEnteredContextData,
            )
            .to_Node_ptr(),
        );
        let index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            saved_entered_context_count,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
        );
        let last_context = CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            data.to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(this as *mut CodeStubAssembler, index),
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_RawPtrT::new_ExternalReference(CodeAssembler::IsolateField(
                &raw mut (*this).base.base_CodeAssembler,
                isolate_field_id::kLastEnteredContext,
            )),
            last_context,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done_rewind);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_rewind);
    }

    pub unsafe fn RunAllPromiseHooks(
        this: *mut Self,
        type_: PromiseHookType,
        context: TNode_Context,
        promise_or_capability: TNode_HeapObject,
    ) {
        let promiseHookFlags = CodeStubAssembler::PromiseHookFlags(this as *mut CodeStubAssembler);
        match type_ {
            promise_hook_type::kBefore => {
                Self::RunPromiseHook(
                    this,
                    Runtime::kPromiseHookBefore,
                    context,
                    promise_or_capability,
                    promiseHookFlags,
                );
            }
            promise_hook_type::kAfter => {
                Self::RunPromiseHook(
                    this,
                    Runtime::kPromiseHookAfter,
                    context,
                    promise_or_capability,
                    promiseHookFlags,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn RunPromiseHook(
        this: *mut Self,
        id: Runtime_FunctionId,
        context: TNode_Context,
        promise_or_capability: TNode_HeapObject,
        promiseHookFlags: TNode_Uint32T,
    ) {
        rt::local!(hook, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(hook, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _hook = rt::guard(hook);
        rt::local!(done_hook, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done_hook, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done_hook = rt::guard(done_hook);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(
                CodeStubAssembler::IsIsolatePromiseHookEnabledOrDebugIsActiveOrHasAsyncEventDelegate_TNode_Uint32T(
                    this as *mut CodeStubAssembler,
                    promiseHookFlags,
                ),
            ),
            hook,
            done_hook,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, hook);
        // Get to the underlying JSPromise instance.
        let promise: TNode_HeapObject = {
            rt::temp!(t_1, __Cr_function_fn_73995);
            rt::temp!(t_2, __Cr_function_fn_73995);
            CodeStubAssembler::Select_HeapObject(
                this as *mut CodeStubAssembler,
                TorqueGeneratedExportedMacrosAssembler::IsPromiseCapability(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    promise_or_capability,
                ),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_f3b95(
                        t_1.p(),
                        MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742 {
                            this_: this,
                            promise_or_capability,
                        },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_63c8b(
                        t_2.p(),
                        MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747 { promise_or_capability },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(promise),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4692e.p() }),
            )),
            done_hook,
            goto_hint::kNone,
        );
        CodeAssembler::CallRuntime_Object_TNode_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            id,
            TNode_Object::new_Context(context),
            promise,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done_hook);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_hook);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742 {
    pub this_: *mut MicrotaskQueueBuiltinsAssembler,
    pub promise_or_capability: TNode_HeapObject,
}

impl MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_742 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                (*this).this_ as *mut CodeStubAssembler,
                (*this).promise_or_capability,
                offset_of!(PromiseCapability, promise_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747 {
    pub promise_or_capability: TNode_HeapObject,
}

impl MicrotaskQueueBuiltinsAssembler_RunPromiseHook_Lambda_747 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_HeapObject { (*this).promise_or_capability }
}

impl Generate {
    pub unsafe fn EnqueueMicrotask(state: *mut CodeAssemblerState) {
        rt::local!(assembler, EnqueueMicrotaskAssembler);
        EnqueueMicrotaskAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"EnqueueMicrotask".as_ptr(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".as_ptr(),
            755,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::EnqueueMicrotask);
        EnqueueMicrotaskAssembler::GenerateEnqueueMicrotaskImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnqueueMicrotaskAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

impl rt::Destroy for EnqueueMicrotaskAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnqueueMicrotaskAssembler) { EnqueueMicrotaskAssembler::dtor(this) }
}

impl EnqueueMicrotaskAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        MicrotaskQueueBuiltinsAssembler::ctor(this as *mut MicrotaskQueueBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateEnqueueMicrotaskImpl(this: *mut Self) {
        let microtask = Self::Parameter_Microtask(
            this,
            EnqueueMicrotaskDescriptor::kMicrotask,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01309.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            EnqueueMicrotaskDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ac563.p() }),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let microtask_queue = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueue(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            TNode_Context::new_NativeContext(native_context),
        );
        // Do not store the microtask if MicrotaskQueue is not available, that may
        // happen when the context shutdown.
        rt::local!(if_shutdown, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_shutdown,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_shutdown = rt::guard(if_shutdown);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_RawPtrT(microtask_queue),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            if_shutdown,
            goto_hint::kNone,
        );
        let ring_buffer = MicrotaskQueueBuiltinsAssembler::GetMicrotaskRingBuffer(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let capacity = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueueCapacity(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let size = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueueSize(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let start = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueueStart(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        rt::local!(if_grow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_grow, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_grow = rt::guard(if_grow);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(size),
                TNode_WordT::new_IntPtrT(capacity),
            )),
            if_grow,
            goto_hint::kNone,
        );
        // |microtask_queue| has an unused slot to store |microtask|.
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            ring_buffer.to_Node_ptr(),
            MicrotaskQueueBuiltinsAssembler::CalculateRingBufferOffset(
                this as *mut MicrotaskQueueBuiltinsAssembler,
                capacity,
                start,
                size,
            )
            .to_Node_ptr(),
            CodeAssembler::BitcastTaggedToWord(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Object::new_Microtask(microtask),
            )
            .to_Node_ptr(),
        );
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                *MicrotaskQueue_kSizeOffset.p() as isize,
            )
            .to_Node_ptr(),
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                size,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            )
            .to_Node_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_grow);
        let isolate_constant = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::call_enqueue_microtask_function(),
        );
        CodeAssembler::CallCFunction_52b8(
            &raw mut (*this).base.base.base_CodeAssembler,
            function.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_constant),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::IntPtr(),
                microtask_queue,
            ),
            make_pair_MachineType_TNode_Microtask_ref(MachineType::AnyTagged(), microtask),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_shutdown);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: EnqueueMicrotaskDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Microtask(
        this: *mut Self,
        index: EnqueueMicrotaskDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Microtask {
        CodeAssembler::Parameter_Microtask(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MicrotaskQueueBuiltinsAssembler::dtor(this as *mut MicrotaskQueueBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn GlobalQueueMicrotask(state: *mut CodeAssemblerState) {
        rt::local!(assembler, GlobalQueueMicrotaskAssembler);
        GlobalQueueMicrotaskAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GlobalQueueMicrotask".as_ptr(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".as_ptr(),
            839,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::GlobalQueueMicrotask);
        GlobalQueueMicrotaskAssembler::GenerateGlobalQueueMicrotaskImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalQueueMicrotaskAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

impl rt::Destroy for GlobalQueueMicrotaskAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalQueueMicrotaskAssembler) { GlobalQueueMicrotaskAssembler::dtor(this) }
}

impl GlobalQueueMicrotaskAssembler {
    pub unsafe fn GenerateGlobalQueueMicrotaskImpl(this: *mut Self) {
        let callback = Self::Parameter_Object(
            this,
            Builtin_GlobalQueueMicrotask_InterfaceDescriptor::kCallback,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d07cc.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_GlobalQueueMicrotask_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3fc9.p() }),
        );
        rt::local!(callback_is_not_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            callback_is_not_callable,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _callback_is_not_callable = rt::guard(callback_is_not_callable);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(callback),
            )),
            callback_is_not_callable,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallable(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    callback,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            callback_is_not_callable,
            goto_hint::kNone,
        );
        // Use the callback's context as the microtask context, per
        // https://webidl.spec.whatwg.org/#js-invoking-callback-functions
        // specifically, getting the "associated realm" of the callback. Per-spec,
        // this is underspecified for non-platform objects, but for function objects
        // we're expected to use the [[Realm]] slot (which is the creation context),
        // and we can do the same for other incoming callbacks.
        rt::local!(callback_has_no_context, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            callback_has_no_context,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _callback_has_no_context = rt::guard(callback_has_no_context);
        let callback_context = CodeStubAssembler::GetCreationContext(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                callback,
                rt::EMPTY.as_ptr(),
            )),
            callback_has_no_context,
        );
        let microtask = TNode_CallableTask::UncheckedCast(
            CodeStubAssembler::AllocateInNewSpace(
                &raw mut (*this).base.base,
                size_of::<CallableTask>() as i32,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            )
            .to_Node_ptr(),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_CallableTask(microtask),
            root_index::kCallableTaskMap,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_CallableTask(microtask),
            offset_of!(CallableTask, base.continuation_preserved_embedder_data_) as i32,
            CodeStubAssembler::GetContinuationPreservedEmbedderData(&raw mut (*this).base.base),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_CallableTask(microtask),
            offset_of!(CallableTask, callable_) as i32,
            callback,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_NativeContext(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_CallableTask(microtask),
            offset_of!(CallableTask, context_) as i32,
            callback_context,
        );
        // TODO(leszeks): Tailcall this builtin, which would require the right
        // argument teardown.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_TNode_CallableTask(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::EnqueueMicrotask,
                TNode_Object::new_Context(context),
                microtask,
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, callback_is_not_callable);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kNotCallable,
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(callback),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, callback_has_no_context);
        // Callables should always have a creation context.
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        MicrotaskQueueBuiltinsAssembler::ctor(this as *mut MicrotaskQueueBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MicrotaskQueueBuiltinsAssembler::dtor(this as *mut MicrotaskQueueBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn RunMicrotasks(state: *mut CodeAssemblerState) {
        rt::local!(assembler, RunMicrotasksAssembler);
        RunMicrotasksAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RunMicrotasks".as_ptr(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".as_ptr(),
            881,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::RunMicrotasks);
        RunMicrotasksAssembler::GenerateRunMicrotasksImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunMicrotasksAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

impl rt::Destroy for RunMicrotasksAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunMicrotasksAssembler) { RunMicrotasksAssembler::dtor(this) }
}

impl RunMicrotasksAssembler {
    pub unsafe fn GenerateRunMicrotasksImpl(this: *mut Self) {
        // Load the current context from the isolate.
        let current_context =
            MicrotaskQueueBuiltinsAssembler::GetCurrentContext(this as *mut MicrotaskQueueBuiltinsAssembler);
        let baseline_entered_context_count =
            MicrotaskQueueBuiltinsAssembler::GetEnteredContextCount(this as *mut MicrotaskQueueBuiltinsAssembler);
        let microtask_queue = Self::UncheckedParameter_RawPtrT(this, RunMicrotasksDescriptor::kMicrotaskQueue);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        let size = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueueSize(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        // Exit if the queue is empty.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(size),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            done,
            goto_hint::kNone,
        );
        let ring_buffer = MicrotaskQueueBuiltinsAssembler::GetMicrotaskRingBuffer(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let capacity = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueueCapacity(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let start = MicrotaskQueueBuiltinsAssembler::GetMicrotaskQueueStart(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let offset = MicrotaskQueueBuiltinsAssembler::CalculateRingBufferStartOffsetWithoutCapacityMask(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            start,
        );
        let microtask_pointer = CodeAssembler::Load_RawPtrT_TNode_WordT(
            &raw mut (*this).base.base.base_CodeAssembler,
            ring_buffer.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(offset),
        );
        let microtask =
            CodeAssembler_CheckedNode_Object_1::to_TNode_Microtask_Microtask(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::BitcastWordToTagged(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_RawPtrT(microtask_pointer),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let new_size = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            size,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
        );
        let new_start = CodeAssembler::WordAnd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                start,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
            CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                capacity,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
        );
        // Remove |microtask| from |ring_buffer| before running it, since its
        // invocation may add another microtask into |ring_buffer|.
        MicrotaskQueueBuiltinsAssembler::SetMicrotaskQueueSize(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
            new_size,
        );
        MicrotaskQueueBuiltinsAssembler::SetMicrotaskQueueStart(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
            new_start,
        );
        MicrotaskQueueBuiltinsAssembler::RunSingleMicrotask(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            current_context,
            baseline_entered_context_count,
            microtask,
        );
        MicrotaskQueueBuiltinsAssembler::IncrementFinishedMicrotaskCount(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        // Reset the "current microtask" on the isolate.
        CodeAssembler::StoreRoot(
            &raw mut (*this).base.base.base_CodeAssembler,
            root_index::kCurrentMicrotask,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
        // Restore the original context and rewind.
        MicrotaskQueueBuiltinsAssembler::RewindEnteredContext(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            baseline_entered_context_count,
        );
        MicrotaskQueueBuiltinsAssembler::SetCurrentContext(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            current_context,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        MicrotaskQueueBuiltinsAssembler::ctor(this as *mut MicrotaskQueueBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_RawPtrT(
        this: *mut Self,
        index: RunMicrotasksDescriptor_ParameterIndices,
    ) -> TNode_RawPtrT {
        CodeAssembler::UncheckedParameter_RawPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MicrotaskQueueBuiltinsAssembler::dtor(this as *mut MicrotaskQueueBuiltinsAssembler);
    }
}
