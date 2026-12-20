// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-microtask-queue-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::PromiseHookType;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1230_VALUE, SOURCE_LOCATION_IMPL_1705_VALUE, SOURCE_LOCATION_IMPL_288_VALUE,
    SOURCE_LOCATION_IMPL_400_VALUE, SOURCE_LOCATION_IMPL_429_VALUE, SOURCE_LOCATION_IMPL_853_VALUE,
    SOURCE_LOCATION_IMPL_931_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT;
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_56, RunMicrotasksDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, RawPtrT, TNode, TNodeTheHole, Uint32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, cast_2, cast_4,
};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::microtask_queue::{
    CAPACITY_OFFSET, FINISHED_MICROTASK_COUNT_OFFSET, RING_BUFFER_OFFSET, SIZE_OFFSET, START_OFFSET,
};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::microtask::{
    AsyncResumeTaskKind, CallableTask, CallbackTask, Microtask, ObjectTraitsAsyncResumeTask,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::False;
use crate::src::objects::promise::{PromiseCapability, PromiseReactionJobTask, PromiseResolveThenableJobTask};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::cppheap_pointer_tag::MICROTASK_QUEUE_TAG;
use crate::src::utils::detachable_vector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl MicrotaskQueueBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn get_microtask_queue(this: *mut Self, native_context: TNode<Context>) -> TNode<RawPtrT> {
        CodeStubAssembler::load_cpp_heap_pointer_from_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_context(native_context),
            NativeContext::MICROTASK_QUEUE_OFFSET as i32,
            MICROTASK_QUEUE_TAG,
        )
    }

    pub unsafe fn get_microtask_ring_buffer(this: *mut Self, microtask_queue: TNode<RawPtrT>) -> TNode<RawPtrT> {
        CodeAssembler::load_with_offset_raw_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            microtask_queue.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                *RING_BUFFER_OFFSET.p() as isize,
            )),
        )
    }

    pub unsafe fn get_microtask_queue_capacity(this: *mut Self, microtask_queue: TNode<RawPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::load_with_offset_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            microtask_queue.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                *CAPACITY_OFFSET.p() as isize,
            )),
        )
    }

    pub unsafe fn get_microtask_queue_size(this: *mut Self, microtask_queue: TNode<RawPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::load_with_offset_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            microtask_queue.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                *SIZE_OFFSET.p() as isize,
            )),
        )
    }

    pub unsafe fn set_microtask_queue_size(this: *mut Self, microtask_queue: TNode<RawPtrT>, new_size: TNode<IntPtrT>) {
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, *SIZE_OFFSET.p() as isize)
                .to_node_ptr(),
            new_size.to_node_ptr(),
        );
    }

    pub unsafe fn get_microtask_queue_start(this: *mut Self, microtask_queue: TNode<RawPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::load_with_offset_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            microtask_queue.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                *START_OFFSET.p() as isize,
            )),
        )
    }

    pub unsafe fn set_microtask_queue_start(
        this: *mut Self,
        microtask_queue: TNode<RawPtrT>,
        new_start: TNode<IntPtrT>,
    ) {
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, *START_OFFSET.p() as isize)
                .to_node_ptr(),
            new_start.to_node_ptr(),
        );
    }

    pub unsafe fn calculate_ring_buffer_offset(
        this: *mut Self,
        capacity: TNode<IntPtrT>,
        start: TNode<IntPtrT>,
        index: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        CodeStubAssembler::times_system_pointer_size(
            this as *mut CodeStubAssembler,
            CodeAssembler::word_and(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, start, index),
                CodeAssembler::int_ptr_sub(
                    &raw mut (*this).base.base_code_assembler,
                    capacity,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                ),
            ),
        )
    }

    pub unsafe fn calculate_ring_buffer_start_offset_without_capacity_mask(
        this: *mut Self,
        start: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        CodeStubAssembler::times_system_pointer_size(this as *mut CodeStubAssembler, start)
    }

    pub unsafe fn prepare_for_context(
        this: *mut Self,
        native_context: TNode<Context>,
        baseline_entered_context_count: TNode<IntPtrT>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        // Skip the microtask execution if the associated context is shutdown.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_raw_ptr_t(Self::get_microtask_queue(this, native_context)),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            bailout,
            GotoHint::None,
        );
        rt::object!(
            done_context = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let last_entered_context = CodeAssembler::load_full_tagged(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(&raw mut (*this).base.base_code_assembler, IsolateFieldId::LastEnteredContext)
                .to_node_ptr(),
        );
        // Fast path: if the context is already active, we don't need to do anything.
        // This optimization is described in the beginning of
        // MicrotaskQueue::run_microtasks().
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_context(native_context),
                TNode::<UnionObject>::from_t_node_object(last_entered_context),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1705_VALUE.p() }),
            )),
            done_context,
            GotoHint::None,
        );
        // Slow path: context switch required.
        // Rewind to the baseline before entering the new context.
        Self::rewind_entered_context(this, baseline_entered_context_count);
        Self::enter_context(this, native_context);
        Self::set_current_context(this, native_context);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_context);
        bind!(this, done_context);
    }

    pub unsafe fn setup_continuation_preserved_embedder_data(this: *mut Self, microtask: TNode<Microtask>) {
        let continuation_preserved_embedder_data = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_microtask(microtask),
            offset_of!(Microtask, continuation_preserved_embedder_data) as i32,
        );
        rt::object!(
            continuation_preserved_data_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // The isolate's continuation preserved embedder data is cleared at the start
        // of run_microtasks and after each microtask, so it only needs to be set if
        // it's not undefined.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                continuation_preserved_embedder_data,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_400_VALUE.p() }),
            )),
            continuation_preserved_data_done,
            GotoHint::None,
        );
        CodeStubAssembler::set_continuation_preserved_embedder_data(
            this as *mut CodeStubAssembler,
            continuation_preserved_embedder_data,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, continuation_preserved_data_done);
        bind!(this, continuation_preserved_data_done);
    }

    pub unsafe fn clear_continuation_preserved_embedder_data(this: *mut Self) {
        CodeStubAssembler::set_continuation_preserved_embedder_data(
            this as *mut CodeStubAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    pub unsafe fn run_single_microtask(
        this: *mut Self,
        current_context: TNode<Context>,
        baseline_entered_context_count: TNode<IntPtrT>,
        microtask: TNode<Microtask>,
    ) {
        CodeAssembler::store_root(
            &raw mut (*this).base.base_code_assembler,
            RootIndex::CurrentMicrotask,
            TNode::<Object>::from_t_node_microtask(microtask),
        );
        Self::setup_continuation_preserved_embedder_data(this, microtask);
        let microtask_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_microtask(microtask),
        );
        let microtask_type = CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, microtask_map);
        rt::object!(
            is_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_callback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_promise_fulfill_reaction_job = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_promise_reject_reaction_job = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_promise_resolve_thenable_job = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_async_resume = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_unreachable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut case_values: [i32; 6] = [
            instance_types::CALLABLE_TASK_TYPE as i32,
            instance_types::CALLBACK_TASK_TYPE as i32,
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [
            is_callable,
            is_callback,
            is_promise_fulfill_reaction_job,
            is_promise_reject_reaction_job,
            is_promise_resolve_thenable_job,
            is_async_resume,
        ];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base_code_assembler,
            microtask_type.to_node_ptr(),
            is_unreachable,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(case_labels),
        );
        bind!(this, is_callable);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::load_object_field_native_context(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(CallableTask, context) as i32,
            );
            Self::prepare_for_context(
                this,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let callable = CodeStubAssembler::load_object_field_js_receiver(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(CallableTask, callable) as i32,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception,
                        var_exception
                    )
                );
                CodeStubAssembler::call_js_any_2::<JSReceiver>(
                    this as *mut CodeStubAssembler,
                    TNode::<Context>::from_t_node_native_context(microtask_context),
                    callable,
                    TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(
                        CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
                    ),
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, if_exception);
            Self::clear_continuation_preserved_embedder_data(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ReportMessageFromMicrotask,
                TNode::<Object>::from_t_node_native_context(microtask_context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        bind!(this, is_callback);
        let microtask_callback = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_microtask(microtask),
            offset_of!(CallbackTask, callback) as i32,
        );
        let microtask_data = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_microtask(microtask),
            offset_of!(CallbackTask, data) as i32,
        );
        // For C++ microtasks we can use an arbitrary context, but
        // setting it to NoContext currently breaks things on Blink side.
        // Therefore we use the current context.
        let microtask_context = current_context;
        // If this turns out to become a bottleneck because of the calls
        // to C++ via c_entry, we can choose to speed them up using a
        // similar mechanism that we use for the CallApiFunction stub,
        // except that calling the MicrotaskCallback is even easier, since
        // it doesn't accept any tagged parameters, doesn't return a value
        // and ignores exceptions.
        //
        // But from our current measurements it doesn't seem to be a
        // serious performance problem, even if the microtask is full
        // of CallHandlerTasks (which is not a realistic use case anyways).

        // Don't create a try-catch block around this call because this function
        // is guaranteed to throw only termination exception which would anyway
        // bubble up to Execution::try_run_microtasks() to shut it down.
        CodeAssembler::call_runtime_function_id_3::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::RunMicrotaskCallback,
            TNode::<Object>::from_t_node_context(microtask_context),
            microtask_callback,
            microtask_data,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, is_promise_resolve_thenable_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::load_native_context(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_object_field_context(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_microtask(microtask),
                    offset_of!(PromiseResolveThenableJobTask, context) as i32,
                ),
            );
            Self::prepare_for_context(
                this,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let promise_to_resolve = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, promise_to_resolve) as i32,
            );
            let then = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, then) as i32,
            );
            let thenable = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, thenable) as i32,
            );
            Self::run_all_promise_hooks(
                this,
                PromiseHookType::Before,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                cast_2!(this, promise_to_resolve),
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception,
                        var_exception
                    )
                );
                rt::object!(
                    if_slow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                rt::object!(
                    call_after_hooks = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                TorqueGeneratedExportedMacrosAssembler::PromiseResolveThenableJobFast(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(microtask_context),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_promise_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        promise_to_resolve,
                        rt::EMPTY.as_ptr(),
                    )),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        thenable,
                        rt::EMPTY.as_ptr(),
                    )),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            then,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    if_slow,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_after_hooks);
                bind!(this, if_slow);
                CodeAssembler::call_builtin_t_node_object::<Object, Object, Object, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::PromiseResolveThenableJob,
                    TNode::<Object>::from_t_node_native_context(microtask_context),
                    promise_to_resolve,
                    thenable,
                    then,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_after_hooks);
                bind!(this, call_after_hooks);
            }
            Self::run_all_promise_hooks(
                this,
                PromiseHookType::After,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                cast_2!(this, promise_to_resolve),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, if_exception);
            Self::clear_continuation_preserved_embedder_data(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ReportMessageFromMicrotask,
                TNode::<Object>::from_t_node_native_context(microtask_context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        bind!(this, is_promise_fulfill_reaction_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::load_native_context(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_object_field_context(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, context) as i32,
                ),
            );
            Self::prepare_for_context(
                this,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let argument = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, argument) as i32,
            );
            let job_handler = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, handler) as i32,
            );
            let promise_or_capability = cast_2!(
                this,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, promise_or_capability) as i32
                )
            );
            // Run the promise before/debug hook if enabled.
            Self::run_all_promise_hooks(
                this,
                PromiseHookType::Before,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception,
                        var_exception
                    )
                );
                rt::object!(
                    if_slow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                rt::object!(
                    call_after_hooks = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                TorqueGeneratedExportedMacrosAssembler::PromiseFulfillReactionJobInline(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(microtask_context),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            argument,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            job_handler,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    promise_or_capability,
                    if_slow,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_after_hooks);
                bind!(this, if_slow);
                CodeAssembler::call_builtin_t_node_object::<Object, Object, HeapObject, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::PromiseFulfillReactionJob,
                    TNode::<Object>::from_t_node_native_context(microtask_context),
                    argument,
                    job_handler,
                    promise_or_capability,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_after_hooks);
                bind!(this, call_after_hooks);
            }
            // Run the promise after/debug hook if enabled.
            Self::run_all_promise_hooks(
                this,
                PromiseHookType::After,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, if_exception);
            Self::clear_continuation_preserved_embedder_data(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ReportMessageFromMicrotask,
                TNode::<Object>::from_t_node_native_context(microtask_context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        bind!(this, is_promise_reject_reaction_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = CodeStubAssembler::load_native_context(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_object_field_context(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, context) as i32,
                ),
            );
            Self::prepare_for_context(
                this,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                baseline_entered_context_count,
                done,
            );
            let argument = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, argument) as i32,
            );
            let job_handler = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, handler) as i32,
            );
            let promise_or_capability = cast_2!(
                this,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, promise_or_capability) as i32
                )
            );
            // Run the promise before/debug hook if enabled.
            Self::run_all_promise_hooks(
                this,
                PromiseHookType::Before,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception,
                        var_exception
                    )
                );
                rt::object!(
                    if_slow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                rt::object!(
                    call_after_hooks = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                TorqueGeneratedExportedMacrosAssembler::PromiseRejectReactionJobInline(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(microtask_context),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            argument,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            job_handler,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    promise_or_capability,
                    if_slow,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_after_hooks);
                bind!(this, if_slow);
                CodeAssembler::call_builtin_t_node_object::<Object, Object, HeapObject, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::PromiseRejectReactionJob,
                    TNode::<Object>::from_t_node_native_context(microtask_context),
                    argument,
                    job_handler,
                    promise_or_capability,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_after_hooks);
                bind!(this, call_after_hooks);
            }
            // Run the promise after/debug hook if enabled.
            Self::run_all_promise_hooks(
                this,
                PromiseHookType::After,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, if_exception);
            Self::clear_continuation_preserved_embedder_data(this);
            // Report unhandled microtask exceptions in respective native context.
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ReportMessageFromMicrotask,
                TNode::<Object>::from_t_node_native_context(microtask_context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        bind!(this, is_async_resume);
        {
            // Specialized handler for resuming async generators/functions when the
            // awaited/yielded value is a non-thenable.  Avoids closure allocation
            // and indirect Call dispatch.
            let generator = <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_object_field(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_microtask(microtask),
                        ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let value = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                ObjectTraitsAsyncResumeTask::VALUE_OFFSET,
            );
            let microtask_context = CodeStubAssembler::get_creation_context_unchecked(
                this as *mut CodeStubAssembler,
                TNode::<JSReceiver>::from_t_node_js_generator_object(generator),
            );
            Self::prepare_for_context(
                this,
                TNode::<Context>::from_t_node_native_context(microtask_context),
                baseline_entered_context_count,
                done,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_exception = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                kind_async_function_await = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let kind = CodeStubAssembler::load_object_field_smi(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_microtask(microtask),
                ObjectTraitsAsyncResumeTask::KIND_OFFSET,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    kind,
                    CodeAssembler::smi_constant_async_resume_task_kind(
                        &raw mut (*this).base.base_code_assembler,
                        AsyncResumeTaskKind::AsyncFunctionAwait,
                    ),
                )),
                kind_async_function_await,
                GotoHint::None,
            );
            // Yield: AsyncGeneratorYieldWithAwaitResolveClosure logic.
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception,
                        var_exception
                    )
                );
                // 1. SetGeneratorNotAwaiting
                CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                    Smi,
                    { MachineRepresentationOf::<Smi>::VALUE as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                    offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
                );
                // 2. AsyncGeneratorResolve(generator, value, false)
                CodeAssembler::call_builtin_t_node_object::<JSGeneratorObject, Object, ReadOnly<False>, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::AsyncGeneratorResolve,
                    TNode::<Object>::from_t_node_native_context(microtask_context),
                    generator,
                    value,
                    CodeStubAssembler::false_constant(this as *mut CodeStubAssembler),
                );
                // 3. AsyncGeneratorResumeNext(generator)
                CodeAssembler::call_builtin_object::<JSGeneratorObject>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::AsyncGeneratorResumeNext,
                    TNode::<Object>::from_t_node_native_context(microtask_context),
                    generator,
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            // AsyncFunctionAwait: resume the async function with Next.
            bind!(this, kind_async_function_await);
            {
                rt::object!(
                    TypedCodeAssemblerVariable<Object>,
                    var_resume_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    if_resume_exception = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                    Smi,
                    { MachineRepresentationOf::<Smi>::VALUE as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                    offset_of!(JSGeneratorObject, resume_mode) as i32,
                    CodeAssembler::smi_constant_resume_mode(
                        &raw mut (*this).base.base_code_assembler,
                        ResumeMode::Next,
                    ),
                );
                {
                    rt::object!(
                        resume_handler = ScopedExceptionHandler::construct_code_assembler_label(
                            &raw mut (*this).base.base_code_assembler,
                            if_resume_exception,
                            var_resume_exception
                        )
                    );
                    CodeAssembler::call_builtin::<Object, JSGeneratorObject, Object>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::ResumeGeneratorTrampoline,
                        TNode::<Object>::from_t_node_native_context(microtask_context),
                        value,
                        generator,
                    );
                }
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, if_resume_exception);
                // Clear the pending message since the exception is converted into a
                // promise rejection rather than propagating as an uncaught exception.
                CodeStubAssembler::set_pending_message(
                    this as *mut CodeStubAssembler,
                    TNodeTheHole::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                        this as *mut CodeStubAssembler,
                    )),
                );
                CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                    Smi,
                    { MachineRepresentationOf::<Smi>::VALUE as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                    offset_of!(JSGeneratorObject, continuation) as i32,
                    CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base_code_assembler,
                        JSGeneratorObject::GENERATOR_CLOSED,
                    ),
                );
                CodeAssembler::call_builtin::<JSGeneratorObject, Object, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::AsyncFunctionReject,
                    TNode::<Object>::from_t_node_native_context(microtask_context),
                    generator,
                    TypedCodeAssemblerVariable::<Object>::value(var_resume_exception),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            }
            bind!(this, if_exception);
            Self::clear_continuation_preserved_embedder_data(this);
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ReportMessageFromMicrotask,
                TNode::<Object>::from_t_node_native_context(microtask_context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        bind!(this, is_unreachable);
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, done);
        Self::clear_continuation_preserved_embedder_data(this);
    }

    pub unsafe fn increment_finished_microtask_count(this: *mut Self, microtask_queue: TNode<RawPtrT>) {
        let count = CodeAssembler::load_with_offset_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            microtask_queue.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                *FINISHED_MICROTASK_COUNT_OFFSET.p() as isize,
            )),
        );
        let new_count = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            count,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                *FINISHED_MICROTASK_COUNT_OFFSET.p() as isize,
            )
            .to_node_ptr(),
            new_count.to_node_ptr(),
        );
    }

    pub unsafe fn get_current_context(this: *mut Self) -> TNode<Context> {
        // TODO(delphick): Add a checked cast. For now this is not possible as context
        // can actually be Tagged<Smi>(0).
        TNode::unchecked_cast(
            CodeAssembler::load_full_tagged(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::isolate_field(&raw mut (*this).base.base_code_assembler, IsolateFieldId::Context)
                    .to_node_ptr(),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn set_current_context(this: *mut Self, context: TNode<Context>) {
        CodeAssembler::store_full_tagged_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            TNode::<RawPtrT>::from_t_node_external_reference(CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::Context,
            )),
            TNode::<Object>::from_t_node_context(context),
        );
    }

    pub unsafe fn get_entered_context_count(this: *mut Self) -> TNode<IntPtrT> {
        CodeAssembler::load_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::EnteredContextCount,
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn enter_context(this: *mut Self, native_context: TNode<Context>) {
        let hsi = CodeAssembler::reinterpret_cast::<RawPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::HandleScopeImplementer,
            )
            .to_node_ptr(),
        );
        let size_offset = CodeAssembler::int_ptr_constant(
            &raw mut (*this).base.base_code_assembler,
            HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*detachable_vector::SIZE_OFFSET.p()) as isize,
        );
        let capacity = CodeAssembler::load_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::EnteredContextCapacity,
            )
            .to_node_ptr(),
        );
        let size = CodeAssembler::load_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::EnteredContextCount,
            )
            .to_node_ptr(),
        );
        rt::object!(
            if_append = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_grow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(size),
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
            )),
            if_grow,
            if_append,
            BranchHint::None,
        );
        bind!(this, if_append);
        let data = CodeAssembler::load_raw_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(&raw mut (*this).base.base_code_assembler, IsolateFieldId::EnteredContextData)
                .to_node_ptr(),
        );
        CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            data,
            CodeStubAssembler::times_system_pointer_size(this as *mut CodeStubAssembler, size),
            TNode::<Object>::from_t_node_context(native_context),
        );
        let new_size = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            size,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            hsi.to_node_ptr(),
            size_offset.to_node_ptr(),
            new_size.to_node_ptr(),
        );
        CodeAssembler::store_full_tagged_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            TNode::<RawPtrT>::from_t_node_external_reference(CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::LastEnteredContext,
            )),
            TNode::<Object>::from_t_node_context(native_context),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, if_grow);
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::call_enter_context_function(),
        );
        CodeAssembler::call_c_function_node::<RawPtrT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::Int32()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), hsi),
            make_pair::<MachineType, TNode<IntPtrT>>(
                MachineType::Pointer(),
                CodeAssembler::bitcast_tagged_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Object>::from_t_node_context(native_context),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
    }

    pub unsafe fn rewind_entered_context(this: *mut Self, saved_entered_context_count: TNode<IntPtrT>) {
        let hsi = CodeAssembler::reinterpret_cast::<RawPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::HandleScopeImplementer,
            )
            .to_node_ptr(),
        );
        let size_offset = CodeAssembler::int_ptr_constant(
            &raw mut (*this).base.base_code_assembler,
            HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*detachable_vector::SIZE_OFFSET.p()) as isize,
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            hsi.to_node_ptr(),
            size_offset.to_node_ptr(),
            saved_entered_context_count.to_node_ptr(),
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_rewind = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(saved_entered_context_count),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_empty,
            if_not_empty,
            BranchHint::None,
        );
        bind!(this, if_empty);
        CodeAssembler::store_full_tagged_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            TNode::<RawPtrT>::from_t_node_external_reference(CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::LastEnteredContext,
            )),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base_code_assembler,
                0,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_rewind);
        bind!(this, if_not_empty);
        let data = CodeAssembler::load_raw_ptr_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::isolate_field(&raw mut (*this).base.base_code_assembler, IsolateFieldId::EnteredContextData)
                .to_node_ptr(),
        );
        let index = CodeAssembler::int_ptr_sub(
            &raw mut (*this).base.base_code_assembler,
            saved_entered_context_count,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
        );
        let last_context = CodeAssembler::load_full_tagged_with_offset(
            &raw mut (*this).base.base_code_assembler,
            data.to_node_ptr(),
            CodeStubAssembler::times_system_pointer_size(this as *mut CodeStubAssembler, index),
        );
        CodeAssembler::store_full_tagged_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            TNode::<RawPtrT>::from_t_node_external_reference(CodeAssembler::isolate_field(
                &raw mut (*this).base.base_code_assembler,
                IsolateFieldId::LastEnteredContext,
            )),
            last_context,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_rewind);
        bind!(this, done_rewind);
    }

    pub unsafe fn run_all_promise_hooks(
        this: *mut Self,
        type_: PromiseHookType,
        context: TNode<Context>,
        promise_or_capability: TNode<HeapObject>,
    ) {
        let promise_hook_flags = CodeStubAssembler::promise_hook_flags(this as *mut CodeStubAssembler);
        match type_ {
            PromiseHookType::Before => {
                Self::run_promise_hook(
                    this,
                    FunctionId::PromiseHookBefore,
                    context,
                    promise_or_capability,
                    promise_hook_flags,
                );
            }
            PromiseHookType::After => {
                Self::run_promise_hook(
                    this,
                    FunctionId::PromiseHookAfter,
                    context,
                    promise_or_capability,
                    promise_hook_flags,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn run_promise_hook(
        this: *mut Self,
        id: FunctionId,
        context: TNode<Context>,
        promise_or_capability: TNode<HeapObject>,
        promise_hook_flags: TNode<Uint32T>,
    ) {
        rt::object!(
            hook = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            done_hook = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(&raw mut (*this).base.base_code_assembler, TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(this as *mut CodeStubAssembler, promise_hook_flags)), hook, done_hook, BranchHint::None);
        bind!(this, hook);
        // Get to the underlying JSPromise instance.
        let promise: TNode<HeapObject> = {
            rt::temp!(t, function_2<TNode<HeapObject>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            CodeStubAssembler::select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                this as *mut CodeStubAssembler,
                TorqueGeneratedExportedMacrosAssembler::IsPromiseCapability(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    promise_or_capability,
                ),
                {
                    function_2::<TNode<HeapObject>>::construct::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2>(
                        t.p(),
                        MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2 { this_: this, promise_or_capability },
                    );
                    t.live()
                },
                {
                    function_2::<TNode<HeapObject>>::construct::<MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure>(
                        t_2.p(),
                        MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure { promise_or_capability },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(promise),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_853_VALUE.p() }),
            )),
            done_hook,
            GotoHint::None,
        );
        CodeAssembler::call_runtime_object_function_id::<HeapObject, Object>(
            &raw mut (*this).base.base_code_assembler,
            id,
            TNode::<Object>::from_t_node_context(context),
            promise,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_hook);
        bind!(this, done_hook);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2 {
    pub this_: *mut MicrotaskQueueBuiltinsAssembler,
    pub promise_or_capability: TNode<HeapObject>,
}

impl MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        CodeAssembler::cast_t_node::<Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeStubAssembler::load_object_field(
                (*this).this_ as *mut CodeStubAssembler,
                (*this).promise_or_capability,
                offset_of!(PromiseCapability, promise) as i32,
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure {
    pub promise_or_capability: TNode<HeapObject>,
}

impl MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> { (*this).promise_or_capability }
}

impl Call<CodeAssemblerCheckedNode<Object, true>, 0> for MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure_2::call(this)
    }
}

impl Call<TNode<HeapObject>, 0> for MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        MicrotaskQueueBuiltinsAssemblerRunPromiseHookClosure::call(this)
    }
}

impl Generate {
    pub unsafe fn EnqueueMicrotask(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EnqueueMicrotaskAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"EnqueueMicrotask".as_ptr(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".as_ptr(),
            755,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::EnqueueMicrotask);
        EnqueueMicrotaskAssembler::generate_enqueue_microtask_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnqueueMicrotaskAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

impl EnqueueMicrotaskAssembler {
    pub unsafe fn generate_enqueue_microtask_impl(this: *mut Self) {
        let microtask = Self::parameter::<Microtask>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_56::Microtask,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_931_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_56::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_429_VALUE.p() }),
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let microtask_queue = MicrotaskQueueBuiltinsAssembler::get_microtask_queue(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            TNode::<Context>::from_t_node_native_context(native_context),
        );
        // Do not store the microtask if MicrotaskQueue is not available, that may
        // happen when the context shutdown.
        rt::object!(
            if_shutdown = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_raw_ptr_t(microtask_queue),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            if_shutdown,
            GotoHint::None,
        );
        let ring_buffer = MicrotaskQueueBuiltinsAssembler::get_microtask_ring_buffer(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let capacity = MicrotaskQueueBuiltinsAssembler::get_microtask_queue_capacity(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let size = MicrotaskQueueBuiltinsAssembler::get_microtask_queue_size(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let start = MicrotaskQueueBuiltinsAssembler::get_microtask_queue_start(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        rt::object!(
            if_grow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(size),
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
            )),
            if_grow,
            GotoHint::None,
        );
        // |microtask_queue| has an unused slot to store |microtask|.
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base.base_code_assembler,
            MachineType::PointerRepresentation(),
            ring_buffer.to_node_ptr(),
            MicrotaskQueueBuiltinsAssembler::calculate_ring_buffer_offset(
                this as *mut MicrotaskQueueBuiltinsAssembler,
                capacity,
                start,
                size,
            )
            .to_node_ptr(),
            CodeAssembler::bitcast_tagged_to_word(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Object>::from_t_node_microtask(microtask),
            )
            .to_node_ptr(),
        );
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base.base_code_assembler,
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, *SIZE_OFFSET.p() as isize)
                .to_node_ptr(),
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                size,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
            )
            .to_node_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
        // |microtask_queue| has no space to store |microtask|. Fall back to C++
        // implementation to grow the buffer.
        bind_2!(this, if_grow);
        let isolate_constant = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::call_enqueue_microtask_function(),
        );
        CodeAssembler::call_c_function::<ExternalReference, RawPtrT, Microtask>(
            &raw mut (*this).base.base.base_code_assembler,
            function.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_constant),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::IntPtr(), microtask_queue),
            make_pair::<MachineType, TNode<Microtask>>(MachineType::AnyTagged(), microtask),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_shutdown);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MicrotaskQueueBuiltinsAssembler::destroy(this as *mut MicrotaskQueueBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        MicrotaskQueueBuiltinsAssembler::construct(this as *mut MicrotaskQueueBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_56,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for EnqueueMicrotaskAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnqueueMicrotaskAssembler) { EnqueueMicrotaskAssembler::destroy(this) }
}

impl Generate {
    /// Implements the HTML queueMicrotask API
    /// https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
    pub unsafe fn GlobalQueueMicrotask(state: *mut CodeAssemblerState) {
        // Implements the HTML queueMicrotask API
        // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
        rt::object!(assembler = GlobalQueueMicrotaskAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GlobalQueueMicrotask".as_ptr(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".as_ptr(),
            839,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::GlobalQueueMicrotask);
        GlobalQueueMicrotaskAssembler::generate_global_queue_microtask_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalQueueMicrotaskAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

impl GlobalQueueMicrotaskAssembler {
    pub unsafe fn generate_global_queue_microtask_impl(this: *mut Self) {
        let callback = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53::Callback,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_288_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1230_VALUE.p() }),
        );
        rt::object!(
            callback_is_not_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(callback),
            )),
            callback_is_not_callable,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                &raw mut (*this).base.base,
                cast_4!(this, callback),
            )),
            callback_is_not_callable,
            GotoHint::None,
        );
        // Use the callback's context as the microtask context, per
        // https://webidl.spec.whatwg.org/#js-invoking-callback-functions
        // specifically, getting the "associated realm" of the callback. Per-spec,
        // this is underspecified for non-platform objects, but for function objects
        // we're expected to use the [[Realm]] slot (which is the creation context),
        // and we can do the same for other incoming callbacks.
        rt::object!(
            callback_has_no_context = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let callback_context = CodeStubAssembler::get_creation_context(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                callback,
                rt::EMPTY.as_ptr(),
            )),
            callback_has_no_context,
        );
        let microtask = TNode::<CallableTask>::unchecked_cast(
            CodeStubAssembler::allocate_in_new_space_i32(
                &raw mut (*this).base.base,
                size_of::<CallableTask>() as i32,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            )
            .to_node_ptr(),
        );
        CodeStubAssembler::store_map_no_write_barrier(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            RootIndex::CallableTaskMap,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            offset_of!(CallableTask, base.continuation_preserved_embedder_data) as i32,
            CodeStubAssembler::get_continuation_preserved_embedder_data(&raw mut (*this).base.base),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            offset_of!(CallableTask, callable) as i32,
            callback,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            NativeContext,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            offset_of!(CallableTask, context) as i32,
            callback_context,
        );
        // TODO(leszeks): Tailcall this builtin, which would require the right
        // argument teardown.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin_object::<CallableTask>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::EnqueueMicrotask,
                TNode::<Object>::from_t_node_context(context),
                microtask,
            ),
        );
        bind_2!(this, callback_is_not_callable);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::NotCallable,
            optional::<TNode<Object>>::from_v_ref(callback),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind_2!(this, callback_has_no_context);
        // Callables should always have a creation context.
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MicrotaskQueueBuiltinsAssembler::destroy(this as *mut MicrotaskQueueBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        MicrotaskQueueBuiltinsAssembler::construct(this as *mut MicrotaskQueueBuiltinsAssembler, state);
        // Implements the HTML queueMicrotask API
        // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Implements the HTML queueMicrotask API
        // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GlobalQueueMicrotaskAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalQueueMicrotaskAssembler) { GlobalQueueMicrotaskAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn RunMicrotasks(state: *mut CodeAssemblerState) {
        rt::object!(assembler = RunMicrotasksAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"RunMicrotasks".as_ptr(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".as_ptr(),
            881,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::RunMicrotasks);
        RunMicrotasksAssembler::generate_run_microtasks_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunMicrotasksAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

impl RunMicrotasksAssembler {
    pub unsafe fn generate_run_microtasks_impl(this: *mut Self) {
        // Load the current context from the isolate.
        let current_context =
            MicrotaskQueueBuiltinsAssembler::get_current_context(this as *mut MicrotaskQueueBuiltinsAssembler);
        let baseline_entered_context_count =
            MicrotaskQueueBuiltinsAssembler::get_entered_context_count(this as *mut MicrotaskQueueBuiltinsAssembler);
        let microtask_queue = Self::unchecked_parameter(this, RunMicrotasksDescriptorParameterIndices::MicrotaskQueue);
        rt::object!(
            loop_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, loop_);
        let size = MicrotaskQueueBuiltinsAssembler::get_microtask_queue_size(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        // Exit if the queue is empty.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(size),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            done,
            GotoHint::None,
        );
        let ring_buffer = MicrotaskQueueBuiltinsAssembler::get_microtask_ring_buffer(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let capacity = MicrotaskQueueBuiltinsAssembler::get_microtask_queue_capacity(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let start = MicrotaskQueueBuiltinsAssembler::get_microtask_queue_start(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        let offset = MicrotaskQueueBuiltinsAssembler::calculate_ring_buffer_start_offset_without_capacity_mask(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            start,
        );
        let microtask_pointer = CodeAssembler::load_with_offset_raw_ptr_t(
            &raw mut (*this).base.base.base_code_assembler,
            ring_buffer.to_node_ptr(),
            TNode::<WordT>::from_t_node_int_ptr_t(offset),
        );
        let microtask =
            <CodeAssemblerCheckedNode<Object, true>>::to_microtask_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::bitcast_word_to_tagged(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_raw_ptr_t(microtask_pointer),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let new_size = CodeAssembler::int_ptr_sub(
            &raw mut (*this).base.base.base_code_assembler,
            size,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
        );
        let new_start = CodeAssembler::word_and(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                start,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
            ),
            CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base.base_code_assembler,
                capacity,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
            ),
        );
        // Remove |microtask| from |ring_buffer| before running it, since its
        // invocation may add another microtask into |ring_buffer|.
        MicrotaskQueueBuiltinsAssembler::set_microtask_queue_size(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
            new_size,
        );
        MicrotaskQueueBuiltinsAssembler::set_microtask_queue_start(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
            new_start,
        );
        MicrotaskQueueBuiltinsAssembler::run_single_microtask(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            current_context,
            baseline_entered_context_count,
            microtask,
        );
        MicrotaskQueueBuiltinsAssembler::increment_finished_microtask_count(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            microtask_queue,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, done);
        // Reset the "current microtask" on the isolate.
        CodeAssembler::store_root(
            &raw mut (*this).base.base.base_code_assembler,
            RootIndex::CurrentMicrotask,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
        // Restore the original context and rewind.
        MicrotaskQueueBuiltinsAssembler::rewind_entered_context(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            baseline_entered_context_count,
        );
        MicrotaskQueueBuiltinsAssembler::set_current_context(
            this as *mut MicrotaskQueueBuiltinsAssembler,
            current_context,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MicrotaskQueueBuiltinsAssembler::destroy(this as *mut MicrotaskQueueBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        MicrotaskQueueBuiltinsAssembler::construct(this as *mut MicrotaskQueueBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: RunMicrotasksDescriptorParameterIndices,
    ) -> TNode<RawPtrT> {
        CodeAssembler::unchecked_parameter::<RawPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for RunMicrotasksAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunMicrotasksAssembler) { RunMicrotasksAssembler::destroy(this) }
}
