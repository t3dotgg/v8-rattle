// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-microtask-queue-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_promise::PromiseHookType;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_128_VALUE, SOURCE_LOCATION_IMPL_146_VALUE, SOURCE_LOCATION_IMPL_1606_VALUE,
    SOURCE_LOCATION_IMPL_1638_VALUE, SOURCE_LOCATION_IMPL_1644_VALUE, SOURCE_LOCATION_IMPL_1809_VALUE,
    SOURCE_LOCATION_IMPL_1810_VALUE, SOURCE_LOCATION_IMPL_1848_VALUE, SOURCE_LOCATION_IMPL_2044_VALUE,
    SOURCE_LOCATION_IMPL_272_VALUE, SOURCE_LOCATION_IMPL_382_VALUE, SOURCE_LOCATION_IMPL_592_VALUE,
    SOURCE_LOCATION_IMPL_819_VALUE, SOURCE_LOCATION_IMPL_887_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_JS_GENERATOR_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_59, RunMicrotasksDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    IntPtrT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf,
    MachineTypeOf, MachineTypeOfSmi, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, RawPtrT, TNode, Uint32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, cast,
};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::microtask_queue::{
    CAPACITY_OFFSET, FINISHED_MICROTASK_COUNT_OFFSET, RING_BUFFER_OFFSET, SIZE_OFFSET, START_OFFSET,
};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{
    AsyncResumeTaskKind, CallableTask, CallbackTask, Microtask, ObjectTraitsAsyncResumeTask,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Undefined};
use crate::src::objects::promise::{PromiseCapability, PromiseReactionJobTask, PromiseResolveThenableJobTask};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::cppheap_pointer_tag::MICROTASK_QUEUE_TAG;
use crate::src::utils::detachable_vector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MicrotaskQueueBuiltinsAssembler, base: CodeStubAssembler);

impl MicrotaskQueueBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub unsafe fn get_microtask_queue(&self, native_context: TNode<Context>) -> TNode<RawPtrT> {
        self.load_cpp_heap_pointer_from_object(
            TNode::from_t_node_context(native_context),
            NativeContext::MICROTASK_QUEUE_OFFSET as i32,
            MICROTASK_QUEUE_TAG,
        )
    }

    pub unsafe fn get_microtask_ring_buffer(&self, microtask_queue: TNode<RawPtrT>) -> TNode<RawPtrT> {
        self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*RING_BUFFER_OFFSET.p() as isize)),
        )
    }

    pub unsafe fn get_microtask_queue_capacity(&self, microtask_queue: TNode<RawPtrT>) -> TNode<IntPtrT> {
        self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*CAPACITY_OFFSET.p() as isize)),
        )
    }

    pub unsafe fn get_microtask_queue_size(&self, microtask_queue: TNode<RawPtrT>) -> TNode<IntPtrT> {
        self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*SIZE_OFFSET.p() as isize)),
        )
    }

    pub unsafe fn set_microtask_queue_size(&self, microtask_queue: TNode<RawPtrT>, new_size: TNode<IntPtrT>) {
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            self.int_ptr_constant(*SIZE_OFFSET.p() as isize).to_node_ptr(),
            new_size.to_node_ptr(),
        );
    }

    pub unsafe fn get_microtask_queue_start(&self, microtask_queue: TNode<RawPtrT>) -> TNode<IntPtrT> {
        self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*START_OFFSET.p() as isize)),
        )
    }

    pub unsafe fn set_microtask_queue_start(&self, microtask_queue: TNode<RawPtrT>, new_start: TNode<IntPtrT>) {
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            self.int_ptr_constant(*START_OFFSET.p() as isize).to_node_ptr(),
            new_start.to_node_ptr(),
        );
    }

    pub unsafe fn calculate_ring_buffer_offset(
        &self,
        capacity: TNode<IntPtrT>,
        start: TNode<IntPtrT>,
        index: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        self.times_system_pointer_size(
            self.word_and(self.int_ptr_add(start, index), self.int_ptr_sub(capacity, self.int_ptr_constant(1))),
        )
    }

    pub unsafe fn calculate_ring_buffer_start_offset_without_capacity_mask(
        &self,
        start: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        self.times_system_pointer_size(start)
    }

    /// Returns the queue of {native_context}, from the isolate's cache if it is
    /// there. Jumps to {if_shutdown} if the context doesn't have a queue any more.
    pub unsafe fn get_microtask_queue_and_update_cache(
        &self,
        native_context: TNode<NativeContext>,
        if_shutdown: Ptr<CodeAssemblerLabel>,
    ) -> TNode<RawPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_microtask_queue = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            cached = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_cached = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_microtask_queue.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let cached_context =
            self.load_full_tagged(self.isolate_field(IsolateFieldId::CurrentMicrotaskNativeContext).to_node_ptr());
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(cached_context),
                TNode::from_t_node_native_context(native_context),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_272_VALUE.p() }),
            )),
            cached,
            not_cached,
            BranchHint::None,
        );
        self.bind(cached);
        var_microtask_queue.assign(self.load::<RawPtrT, MachineTypeOf<RawPtrT>>(
            self.isolate_field(IsolateFieldId::CurrentMicrotaskQueue).to_node_ptr(),
        ));
        self.goto(done);
        self.bind(not_cached);
        var_microtask_queue.assign(self.get_microtask_queue(TNode::from_t_node_native_context(native_context)));
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::<WordT>::from_t_node_raw_ptr_t(var_microtask_queue.value()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_shutdown,
            GotoHint::None,
        );
        self.store_full_tagged_no_write_barrier(
            TNode::<RawPtrT>::from_t_node_external_reference(
                self.isolate_field(IsolateFieldId::CurrentMicrotaskNativeContext),
            ),
            TNode::from_t_node_native_context(native_context),
        );
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            self.isolate_field(IsolateFieldId::CurrentMicrotaskQueue).to_node_ptr(),
            var_microtask_queue.value().to_node_ptr(),
        );
        self.goto(done);
        self.bind(done);
        var_microtask_queue.value()
    }

    pub unsafe fn prepare_for_context(
        &self,
        native_context: TNode<NativeContext>,
        baseline_entered_context_count: TNode<IntPtrT>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        // Skip the microtask execution if the associated context is shutdown.
        self.get_microtask_queue_and_update_cache(native_context, bailout);
        rt::object!(
            done_context =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let last_entered_context =
            self.load_full_tagged(self.isolate_field(IsolateFieldId::LastEnteredContext).to_node_ptr());
        // Fast path: if the context is already active, we don't need to do anything.
        // This optimization is described in the beginning of
        // MicrotaskQueue::run_microtasks().
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_native_context(native_context),
                TNode::from_t_node_object(last_entered_context),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1809_VALUE.p() }),
            )),
            done_context,
            GotoHint::None,
        );
        // Slow path: context switch required.
        // Rewind to the baseline before entering the new context.
        self.rewind_entered_context(baseline_entered_context_count);
        self.enter_context(TNode::from_t_node_native_context(native_context));
        self.set_current_context(TNode::from_t_node_native_context(native_context));
        self.goto(done_context);
        self.bind(done_context);
    }

    pub unsafe fn setup_continuation_preserved_embedder_data(&self, microtask: TNode<Microtask>) {
        let continuation_preserved_embedder_data = self.load_object_field(
            TNode::from_t_node_microtask(microtask),
            offset_of!(Microtask, continuation_preserved_embedder_data) as i32,
        );
        rt::object!(
            continuation_preserved_data_done =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // The isolate's continuation preserved embedder data is cleared at the start
        // of run_microtasks and after each microtask, so it only needs to be set if
        // it's not undefined.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                continuation_preserved_embedder_data,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_146_VALUE.p() }),
            )),
            continuation_preserved_data_done,
            GotoHint::None,
        );
        self.set_continuation_preserved_embedder_data(continuation_preserved_embedder_data);
        self.goto(continuation_preserved_data_done);
        self.bind(continuation_preserved_data_done);
    }

    pub unsafe fn clear_continuation_preserved_embedder_data(&self) {
        self.set_continuation_preserved_embedder_data(TNode::from_t_node_undefined_read_only(
            self.undefined_constant(),
        ));
    }

    pub unsafe fn run_single_microtask(
        &self,
        current_context: TNode<Context>,
        baseline_entered_context_count: TNode<IntPtrT>,
        microtask: TNode<Microtask>,
    ) {
        self.store_root(RootIndex::CurrentMicrotask, TNode::from_t_node_microtask(microtask));
        self.setup_continuation_preserved_embedder_data(microtask);
        rt::object!(
            is_other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_callback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_promise_fulfill_reaction_job =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_promise_reject_reaction_job =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_promise_resolve_thenable_job =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_async_resume =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_unreachable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // An async function to resume with a value.
        rt::object!(
            TypedCodeAssemblerVariable<NativeContext>,
            var_resume_context = TypedCodeAssemblerVariable::<NativeContext>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSGeneratorObject>,
            var_resume_function = TypedCodeAssemblerVariable::<JSGeneratorObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_GENERATOR_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_resume_value = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            resume_async_function =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check for the frequent types first.
        let microtask_map = self.load_map(TNode::from_t_node_microtask(microtask));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(microtask_map),
                TNode::from_t_node_map_read_only(self.promise_fulfill_reaction_job_task_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_592_VALUE.p() }),
            )),
            is_promise_fulfill_reaction_job,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(microtask_map),
                TNode::from_t_node_map_read_only(self.async_resume_task_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_819_VALUE.p() }),
            )),
            is_async_resume,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(microtask_map),
                TNode::from_t_node_map_read_only(self.promise_resolve_thenable_job_task_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2044_VALUE.p() }),
            )),
            is_promise_resolve_thenable_job,
            is_other,
            BranchHint::None,
        );
        self.bind(is_other);
        let microtask_type = self.load_map_instance_type(microtask_map);
        let mut case_values: [i32; 3] = [
            instance_types::CALLABLE_TASK_TYPE as i32,
            instance_types::CALLBACK_TASK_TYPE as i32,
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        ];
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 3] = [is_callable, is_callback, is_promise_reject_reaction_job];
        self.switch_i32(
            microtask_type.to_node_ptr(),
            is_unreachable,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_labels),
        );
        self.bind(is_callable);
        {
            // Enter the context of the {microtask}.
            let microtask_context = self.load_object_field_as::<NativeContext, MachineTypeOf_2<NativeContext>>(
                TNode::from_t_node_microtask(microtask),
                offset_of!(CallableTask, context) as i32,
            );
            self.prepare_for_context(microtask_context, baseline_entered_context_count, done);
            let callable = self.load_object_field_as::<JSReceiver, MachineTypeOf_2<JSReceiver>>(
                TNode::from_t_node_microtask(microtask),
                offset_of!(CallableTask, callable) as i32,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                self.call_js_any_2::<JSReceiver>(
                    TNode::from_t_node_native_context(microtask_context),
                    callable,
                    TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                );
            }
            self.goto(done);
            self.bind(if_exception);
            self.clear_continuation_preserved_embedder_data();
            // Report unhandled microtask exceptions in respective native context.
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReportMessageFromMicrotask,
                TNode::from_t_node_native_context(microtask_context),
                var_exception.value(),
            );
            self.goto(done);
        }
        self.bind(is_callback);
        let microtask_callback =
            self.load_object_field(TNode::from_t_node_microtask(microtask), offset_of!(CallbackTask, callback) as i32);
        let microtask_data =
            self.load_object_field(TNode::from_t_node_microtask(microtask), offset_of!(CallbackTask, data) as i32);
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
        self.call_runtime_with_2_args::<Object>(
            FunctionId::RunMicrotaskCallback,
            TNode::from_t_node_context(microtask_context),
            microtask_callback,
            microtask_data,
        );
        self.goto(done);
        self.bind(is_promise_resolve_thenable_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = self.load_object_field_as::<NativeContext, MachineTypeOf_2<NativeContext>>(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, context) as i32,
            );
            self.prepare_for_context(microtask_context, baseline_entered_context_count, done);
            rt::object!(
                if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.base_torque_generated_exported_macros_assembler.MorphPromiseResolveThenableJobTask(
                TNode::from_t_node_native_context(microtask_context),
                microtask_context,
                TNode::unchecked_cast(microtask.to_node_ptr()),
                if_slow,
            );
            self.goto(done);
            self.bind(if_slow);
            let promise_to_resolve = self.load_object_field(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, promise_to_resolve) as i32,
            );
            let then = self.load_object_field(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, then) as i32,
            );
            let thenable = self.load_object_field(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseResolveThenableJobTask, thenable) as i32,
            );
            self.run_all_promise_hooks(
                PromiseHookType::Before,
                TNode::from_t_node_native_context(microtask_context),
                cast!(self, promise_to_resolve, Object, HeapObject),
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                self.call_builtin_with_3_args::<Object, Object, Object, Object>(
                    builtin::PromiseResolveThenableJob,
                    TNode::from_t_node_native_context(microtask_context),
                    promise_to_resolve,
                    thenable,
                    then,
                );
            }
            self.run_all_promise_hooks(
                PromiseHookType::After,
                TNode::from_t_node_native_context(microtask_context),
                cast!(self, promise_to_resolve, Object, HeapObject),
            );
            self.goto(done);
            self.bind(if_exception);
            self.clear_continuation_preserved_embedder_data();
            // Report unhandled microtask exceptions in respective native context.
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReportMessageFromMicrotask,
                TNode::from_t_node_native_context(microtask_context),
                var_exception.value(),
            );
            self.goto(done);
        }
        self.bind(is_promise_fulfill_reaction_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = self.load_object_field_as::<NativeContext, MachineTypeOf_2<NativeContext>>(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, context) as i32,
            );
            self.prepare_for_context(microtask_context, baseline_entered_context_count, done);
            let argument = cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, argument) as i32
                ),
                Object,
                JSAny
            );
            let job_handler = cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, handler) as i32
                ),
                Object,
                HeapObject
            );
            let promise_or_capability = cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, promise_or_capability) as i32
                ),
                Object,
                HeapObject
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<JSAny>,
                var_resolution = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
                >(argument, self.base_code_assembler.p())
            );
            rt::object!(
                if_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_function =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_function_throws =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_hooks =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_hooks_after_call =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                resolve =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_capability =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                generic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // Most reactions have a function as handler or none at all, and there are
            // no promise hooks and no debugger. That is done here, all else in the
            // builtin PromiseFulfillReactionJob.
            self.goto_if(
                TNode::from_t_node(self.needs_any_promise_hooks_with_flags(self.promise_hook_flags())),
                if_hooks,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(job_handler),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_887_VALUE.p() }),
                )),
                resolve,
                GotoHint::None,
            );
            let job_handler_type = self.load_instance_type(job_handler);
            // Not for a class: Call() throws if it gets one, call_function() runs it.
            self.goto_if(
                TNode::from_t_node(self.is_in_range_instance_type(
                    TNode::from_t_node_uint16_t(job_handler_type),
                    instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
                    instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
                )),
                if_function,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.instance_type_equal(
                    TNode::from_t_node_uint16_t(job_handler_type),
                    instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
                )),
                generic,
                GotoHint::None,
            );
            // An async function that awaited the promise.
            var_resume_context.assign(microtask_context);
            var_resume_function.assign(cast!(self, job_handler, HeapObject, JSGeneratorObject));
            var_resume_value.assign(TNode::<Object>::from_t_node_js_any(argument));
            self.goto(resume_async_function);
            self.bind(if_function);
            {
                // predict_exception_catch_at_frame() knows that an exception of the
                // function rejects the promise.
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_function_throws,
                        var_exception
                    )
                );
                var_resolution.assign(self.call_function_js_any_2(
                    TNode::from_t_node_native_context(microtask_context),
                    cast!(self, job_handler, HeapObject, JSFunction),
                    TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                    argument,
                ));
            }
            // The reactions that await makes have no promise for the result.
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(promise_or_capability),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1606_VALUE.p() }),
                )),
                done,
                GotoHint::None,
            );
            // The function may have turned on hooks or the debugger.
            self.branch_integral_t(
                TNode::from_t_node(self.needs_any_promise_hooks_with_flags(self.promise_hook_flags())),
                if_hooks_after_call,
                resolve,
                BranchHint::None,
            );
            self.bind(resolve);
            {
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_map(self.load_map(promise_or_capability)),
                        TNode::from_t_node_map_read_only(self.promise_capability_map_constant()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1810_VALUE.p() }),
                    )),
                    if_capability,
                    GotoHint::None,
                );
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                self.base_torque_generated_exported_macros_assembler.ResolvePromiseInline(
                    TNode::from_t_node_native_context(microtask_context),
                    microtask_context,
                    cast!(self, promise_or_capability, HeapObject, JSPromise),
                    var_resolution.value(),
                );
                self.goto(done);
            }
            self.bind(if_capability);
            {
                // The builtin calls the resolve function of the capability.
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                self.call_builtin_with_3_args::<Object, JSAny, ReadOnly<Undefined>, HeapObject>(
                    builtin::PromiseFulfillReactionJob,
                    TNode::from_t_node_native_context(microtask_context),
                    var_resolution.value(),
                    self.undefined_constant(),
                    promise_or_capability,
                );
                self.goto(done);
            }
            self.bind(if_hooks_after_call);
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                self.call_builtin_with_3_args::<Object, JSAny, ReadOnly<Undefined>, HeapObject>(
                    builtin::PromiseFulfillReactionJob,
                    TNode::from_t_node_native_context(microtask_context),
                    var_resolution.value(),
                    self.undefined_constant(),
                    promise_or_capability,
                );
                self.run_all_promise_hooks(
                    PromiseHookType::After,
                    TNode::from_t_node_native_context(microtask_context),
                    promise_or_capability,
                );
                self.goto(done);
            }
            self.bind(if_function_throws);
            {
                // The exception becomes a rejection, so nobody has to report it.
                self.set_pending_message(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                self.call_builtin_with_3_args::<Object, Object, ReadOnly<Undefined>, HeapObject>(
                    builtin::PromiseRejectReactionJob,
                    TNode::from_t_node_native_context(microtask_context),
                    var_exception.value(),
                    self.undefined_constant(),
                    promise_or_capability,
                );
                self.run_all_promise_hooks(
                    PromiseHookType::After,
                    TNode::from_t_node_native_context(microtask_context),
                    promise_or_capability,
                );
                self.goto(done);
            }
            self.bind(if_hooks);
            // Run the promise before/debug hook if enabled.
            self.run_all_promise_hooks(
                PromiseHookType::Before,
                TNode::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            self.goto(generic);
            self.bind(generic);
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                rt::object!(
                    if_slow =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                rt::object!(
                    call_after_hooks = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.base_torque_generated_exported_macros_assembler.PromiseFulfillReactionJobInline(
                    TNode::from_t_node_native_context(microtask_context),
                    argument,
                    cast!(self, job_handler, HeapObject, JSAny),
                    promise_or_capability,
                    if_slow,
                );
                self.goto(call_after_hooks);
                self.bind(if_slow);
                self.call_builtin_with_3_args::<Object, JSAny, HeapObject, HeapObject>(
                    builtin::PromiseFulfillReactionJob,
                    TNode::from_t_node_native_context(microtask_context),
                    argument,
                    job_handler,
                    promise_or_capability,
                );
                self.goto(call_after_hooks);
                self.bind(call_after_hooks);
            }
            // Run the promise after/debug hook if enabled.
            self.run_all_promise_hooks(
                PromiseHookType::After,
                TNode::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            self.goto(done);
            self.bind(if_exception);
            self.clear_continuation_preserved_embedder_data();
            // Report unhandled microtask exceptions in respective native context.
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReportMessageFromMicrotask,
                TNode::from_t_node_native_context(microtask_context),
                var_exception.value(),
            );
            self.goto(done);
        }
        self.bind(is_promise_reject_reaction_job);
        {
            // Enter the context of the {microtask}.
            let microtask_context = self.load_object_field_as::<NativeContext, MachineTypeOf_2<NativeContext>>(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, context) as i32,
            );
            self.prepare_for_context(microtask_context, baseline_entered_context_count, done);
            let argument = self.load_object_field(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, argument) as i32,
            );
            let job_handler = self.load_object_field(
                TNode::from_t_node_microtask(microtask),
                offset_of!(PromiseReactionJobTask, handler) as i32,
            );
            let promise_or_capability = cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_microtask(microtask),
                    offset_of!(PromiseReactionJobTask, promise_or_capability) as i32
                ),
                Object,
                HeapObject
            );
            // Run the promise before/debug hook if enabled.
            self.run_all_promise_hooks(
                PromiseHookType::Before,
                TNode::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                rt::object!(
                    if_slow =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                rt::object!(
                    call_after_hooks = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.base_torque_generated_exported_macros_assembler.PromiseRejectReactionJobInline(
                    TNode::from_t_node_native_context(microtask_context),
                    cast!(self, argument, Object, JSAny),
                    cast!(self, job_handler, Object, JSAny),
                    promise_or_capability,
                    if_slow,
                );
                self.goto(call_after_hooks);
                self.bind(if_slow);
                self.call_builtin_with_3_args::<Object, Object, Object, HeapObject>(
                    builtin::PromiseRejectReactionJob,
                    TNode::from_t_node_native_context(microtask_context),
                    argument,
                    job_handler,
                    promise_or_capability,
                );
                self.goto(call_after_hooks);
                self.bind(call_after_hooks);
            }
            // Run the promise after/debug hook if enabled.
            self.run_all_promise_hooks(
                PromiseHookType::After,
                TNode::from_t_node_native_context(microtask_context),
                promise_or_capability,
            );
            self.goto(done);
            self.bind(if_exception);
            self.clear_continuation_preserved_embedder_data();
            // Report unhandled microtask exceptions in respective native context.
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReportMessageFromMicrotask,
                TNode::from_t_node_native_context(microtask_context),
                var_exception.value(),
            );
            self.goto(done);
        }
        self.bind(is_async_resume);
        {
            // Specialized handler for resuming async generators/functions when the
            // awaited/yielded value is a non-thenable.  Avoids closure allocation
            // and indirect Call dispatch.
            let generator = cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_microtask(microtask),
                    ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET
                ),
                Object,
                JSGeneratorObject
            );
            let value = self
                .load_object_field(TNode::from_t_node_microtask(microtask), ObjectTraitsAsyncResumeTask::VALUE_OFFSET);
            let microtask_context =
                self.get_creation_context_unchecked(TNode::from_t_node_js_generator_object(generator));
            self.prepare_for_context(microtask_context, baseline_entered_context_count, done);
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                kind_async_function_await =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                kind_yield =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let kind = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
                TNode::from_t_node_microtask(microtask),
                ObjectTraitsAsyncResumeTask::KIND_OFFSET,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.smi_equal(
                    kind,
                    self.smi_constant_async_resume_task_kind(AsyncResumeTaskKind::AsyncFunctionAwait),
                )),
                kind_async_function_await,
                kind_yield,
                BranchHint::None,
            );
            self.bind(kind_async_function_await);
            var_resume_context.assign(microtask_context);
            var_resume_function.assign(generator);
            var_resume_value.assign(value);
            self.goto(resume_async_function);
            // Yield: AsyncGeneratorYieldWithAwaitResolveClosure logic.
            self.bind(kind_yield);
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                // 1. SetGeneratorNotAwaiting
                self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                    TNode::from_t_node_js_generator_object(generator),
                    offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
                    self.smi_constant_i32(0),
                );
                // 2. AsyncGeneratorResolve(generator, value, false)
                self.call_builtin_with_3_args::<Object, JSGeneratorObject, Object, ReadOnly<False>>(
                    builtin::AsyncGeneratorResolve,
                    TNode::from_t_node_native_context(microtask_context),
                    generator,
                    value,
                    self.false_constant(),
                );
                // 3. AsyncGeneratorResumeNext(generator)
                self.call_builtin_with_arg::<Object, JSGeneratorObject>(
                    builtin::AsyncGeneratorResumeNext,
                    TNode::from_t_node_native_context(microtask_context),
                    generator,
                );
            }
            self.goto(done);
            self.bind(if_exception);
            self.clear_continuation_preserved_embedder_data();
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReportMessageFromMicrotask,
                TNode::from_t_node_native_context(microtask_context),
                var_exception.value(),
            );
            self.goto(done);
        }
        // AsyncFunctionAwait: resume the async function with Next.
        self.bind(resume_async_function);
        {
            let microtask_context = var_resume_context.value();
            let generator = var_resume_function.value();
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_resume_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_resume_exception =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, resume_mode) as i32,
                self.smi_constant_resume_mode(ResumeMode::Next),
            );
            {
                rt::object!(
                    resume_handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_resume_exception,
                        var_resume_exception
                    )
                );
                self.call_builtin_with_2_args::<Object, Object, JSGeneratorObject>(
                    builtin::ResumeGeneratorTrampoline,
                    TNode::from_t_node_native_context(microtask_context),
                    var_resume_value.value(),
                    generator,
                );
            }
            self.goto(done);
            self.bind(if_resume_exception);
            // Clear the pending message since the exception is converted into a
            // promise rejection rather than propagating as an uncaught exception.
            self.set_pending_message(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, continuation) as i32,
                self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED),
            );
            self.call_builtin_with_2_args::<Object, JSGeneratorObject, Object>(
                builtin::AsyncFunctionReject,
                TNode::from_t_node_native_context(microtask_context),
                generator,
                var_resume_exception.value(),
            );
            self.goto(done);
        }
        self.bind(is_unreachable);
        self.unreachable();
        self.bind(done);
        self.clear_continuation_preserved_embedder_data();
    }

    pub unsafe fn increment_finished_microtask_count(&self, microtask_queue: TNode<RawPtrT>) {
        let count = self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
            microtask_queue.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*FINISHED_MICROTASK_COUNT_OFFSET.p() as isize)),
        );
        let new_count = self.int_ptr_add(count, self.int_ptr_constant(1));
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            self.int_ptr_constant(*FINISHED_MICROTASK_COUNT_OFFSET.p() as isize).to_node_ptr(),
            new_count.to_node_ptr(),
        );
    }

    pub unsafe fn get_current_context(&self) -> TNode<Context> {
        // TODO(delphick): Add a checked cast. For now this is not possible as context
        // can actually be Tagged<Smi>(0).
        TNode::unchecked_cast(
            self.load_full_tagged(self.isolate_field(IsolateFieldId::Context).to_node_ptr()).to_node_ptr(),
        )
    }

    pub unsafe fn set_current_context(&self, context: TNode<Context>) {
        self.store_full_tagged_no_write_barrier(
            TNode::<RawPtrT>::from_t_node_external_reference(self.isolate_field(IsolateFieldId::Context)),
            TNode::from_t_node_context(context),
        );
    }

    pub unsafe fn get_entered_context_count(&self) -> TNode<IntPtrT> {
        self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(
            self.isolate_field(IsolateFieldId::EnteredContextCount).to_node_ptr(),
        )
    }

    pub unsafe fn enter_context(&self, native_context: TNode<Context>) {
        let hsi =
            self.reinterpret_cast::<RawPtrT>(self.isolate_field(IsolateFieldId::HandleScopeImplementer).to_node_ptr());
        let size_offset = self.int_ptr_constant(
            HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*detachable_vector::SIZE_OFFSET.p()) as isize,
        );
        let capacity = self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(
            self.isolate_field(IsolateFieldId::EnteredContextCapacity).to_node_ptr(),
        );
        let size = self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(
            self.isolate_field(IsolateFieldId::EnteredContextCount).to_node_ptr(),
        );
        rt::object!(
            if_append =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_grow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.word_equal(TNode::from_t_node_int_ptr_t(size), TNode::from_t_node_int_ptr_t(capacity)),
            ),
            if_grow,
            if_append,
            BranchHint::None,
        );
        self.bind(if_append);
        let data = self.load::<RawPtrT, MachineTypeOf<RawPtrT>>(
            self.isolate_field(IsolateFieldId::EnteredContextData).to_node_ptr(),
        );
        self.store_full_tagged_no_write_barrier_int_ptr_t(
            data,
            self.times_system_pointer_size(size),
            TNode::from_t_node_context(native_context),
        );
        let new_size = self.int_ptr_add(size, self.int_ptr_constant(1));
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            hsi.to_node_ptr(),
            size_offset.to_node_ptr(),
            new_size.to_node_ptr(),
        );
        self.store_full_tagged_no_write_barrier(
            TNode::<RawPtrT>::from_t_node_external_reference(self.isolate_field(IsolateFieldId::LastEnteredContext)),
            TNode::from_t_node_context(native_context),
        );
        self.goto(done);
        self.bind(if_grow);
        let function = self.external_constant(ExternalReference::call_enter_context_function());
        self.call_c_function_with_2_cargs::<RawPtrT, IntPtrT>(
            function.to_node_ptr(),
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                hsi,
            ),
            make_pair::<MachineType, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::Pointer(),
                self.bitcast_tagged_to_word(TNode::from_t_node_context(native_context)),
            ),
        );
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn rewind_entered_context(&self, saved_entered_context_count: TNode<IntPtrT>) {
        let hsi =
            self.reinterpret_cast::<RawPtrT>(self.isolate_field(IsolateFieldId::HandleScopeImplementer).to_node_ptr());
        let size_offset = self.int_ptr_constant(
            HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*detachable_vector::SIZE_OFFSET.p()) as isize,
        );
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            hsi.to_node_ptr(),
            size_offset.to_node_ptr(),
            saved_entered_context_count.to_node_ptr(),
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_empty =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_rewind =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(saved_entered_context_count),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_empty,
            if_not_empty,
            BranchHint::None,
        );
        self.bind(if_empty);
        self.store_full_tagged_no_write_barrier(
            TNode::<RawPtrT>::from_t_node_external_reference(self.isolate_field(IsolateFieldId::LastEnteredContext)),
            TNode::from_t_node_smi(self.smi_constant_i32(0)),
        );
        self.goto(done_rewind);
        self.bind(if_not_empty);
        let data = self.load::<RawPtrT, MachineTypeOf<RawPtrT>>(
            self.isolate_field(IsolateFieldId::EnteredContextData).to_node_ptr(),
        );
        let index = self.int_ptr_sub(saved_entered_context_count, self.int_ptr_constant(1));
        let last_context = self.load_full_tagged_with_offset(data.to_node_ptr(), self.times_system_pointer_size(index));
        self.store_full_tagged_no_write_barrier(
            TNode::<RawPtrT>::from_t_node_external_reference(self.isolate_field(IsolateFieldId::LastEnteredContext)),
            last_context,
        );
        self.goto(done_rewind);
        self.bind(done_rewind);
    }

    pub unsafe fn run_all_promise_hooks(
        &self,
        type_: PromiseHookType,
        context: TNode<Context>,
        promise_or_capability: TNode<HeapObject>,
    ) {
        let promise_hook_flags = self.promise_hook_flags();
        match type_ {
            PromiseHookType::Before => {
                self.run_promise_hook(
                    FunctionId::PromiseHookBefore,
                    context,
                    promise_or_capability,
                    promise_hook_flags,
                );
            }
            PromiseHookType::After => {
                self.run_promise_hook(FunctionId::PromiseHookAfter, context, promise_or_capability, promise_hook_flags);
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn run_promise_hook(
        &self,
        id: FunctionId,
        context: TNode<Context>,
        promise_or_capability: TNode<HeapObject>,
        promise_hook_flags: TNode<Uint32T>,
    ) {
        rt::object!(
            hook = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done_hook =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(
                    promise_hook_flags,
                ),
            ),
            hook,
            done_hook,
            BranchHint::None,
        );
        self.bind(hook);
        // Get to the underlying JSPromise instance.
        let promise: TNode<HeapObject> = {
            let a = self.base_torque_generated_exported_macros_assembler.IsPromiseCapability(promise_or_capability);
            rt::object!(
                function_3<TNode<HeapObject>>,
                t = function_3::<TNode<HeapObject>>::construct::<RunPromiseHookClosure>(RunPromiseHookClosure {
                    this_: self.p(),
                    promise_or_capability
                })
            );
            rt::scoped!(function_3<TNode<HeapObject>>, t_2 = rt::function!(move || promise_or_capability));
            self.select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                a,
                t,
                t_2.p(),
                BranchHint::None,
            )
        };
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(promise),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1638_VALUE.p() }),
            )),
            done_hook,
            GotoHint::None,
        );
        self.call_runtime_with_arg_2::<Object, HeapObject>(id, TNode::from_t_node_context(context), promise);
        self.goto(done_hook);
        self.bind(done_hook);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunPromiseHookClosure {
    pub this_: Ptr<MicrotaskQueueBuiltinsAssembler>,
    pub promise_or_capability: TNode<HeapObject>,
}

impl RunPromiseHookClosure {
    #[inline]
    pub unsafe fn call(&self) -> CodeAssemblerCheckedNode<Object, true> {
        cast!(
            self,
            self.this_.load_object_field(self.promise_or_capability, offset_of!(PromiseCapability, promise) as i32)
        )
    }
}

impl Generate {
    pub unsafe fn EnqueueMicrotask(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EnqueueMicrotaskAssembler::construct(state));
        state.set_initial_debug_information(
            c"EnqueueMicrotask".p(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".p(),
            899,
        );
        assembler.emit_builtin_prolog(builtin::EnqueueMicrotask);
        assembler.generate_enqueue_microtask_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnqueueMicrotaskAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

rt::derives!(EnqueueMicrotaskAssembler, base: MicrotaskQueueBuiltinsAssembler);

impl EnqueueMicrotaskAssembler {
    pub unsafe fn generate_enqueue_microtask_impl(&self) {
        let microtask = self.parameter::<Microtask>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_59::Microtask,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_382_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_59::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1848_VALUE.p() }),
        );
        // Do not store the microtask if MicrotaskQueue is not available, that may
        // happen when the context shutdown.
        rt::object!(
            if_shutdown = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let microtask_queue = self.get_microtask_queue_and_update_cache(self.load_native_context(context), if_shutdown);
        let ring_buffer = self.get_microtask_ring_buffer(microtask_queue);
        let capacity = self.get_microtask_queue_capacity(microtask_queue);
        let size = self.get_microtask_queue_size(microtask_queue);
        let start = self.get_microtask_queue_start(microtask_queue);
        rt::object!(
            if_grow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(
                self.int_ptr_equal(TNode::from_t_node_int_ptr_t(size), TNode::from_t_node_int_ptr_t(capacity)),
            ),
            if_grow,
            GotoHint::None,
        );
        // |microtask_queue| has an unused slot to store |microtask|.
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            ring_buffer.to_node_ptr(),
            self.calculate_ring_buffer_offset(capacity, start, size).to_node_ptr(),
            self.bitcast_tagged_to_word(TNode::from_t_node_microtask(microtask)).to_node_ptr(),
        );
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            microtask_queue.to_node_ptr(),
            self.int_ptr_constant(*SIZE_OFFSET.p() as isize).to_node_ptr(),
            self.int_ptr_add(size, self.int_ptr_constant(1)).to_node_ptr(),
        );
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        // |microtask_queue| has no space to store |microtask|. Fall back to C++
        // implementation to grow the buffer.
        self.bind(if_grow);
        let isolate_constant = self.external_constant(ExternalReference::isolate_address());
        let function = self.external_constant(ExternalReference::call_enqueue_microtask_function());
        self.call_c_function_with_3_cargs::<ExternalReference, RawPtrT, Microtask>(
            function.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                isolate_constant,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::IntPtr(),
                microtask_queue,
            ),
            make_pair::<MachineType, Ptr<TNode<Microtask>>, _, _, MachineType, TNode<Microtask>>(
                MachineType::AnyTagged(),
                microtask,
            ),
        );
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(if_shutdown);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        MicrotaskQueueBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_59,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for EnqueueMicrotaskAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnqueueMicrotaskAssembler) { EnqueueMicrotaskAssembler::destroy(&*this) }
}

impl Generate {
    /// Implements the HTML queueMicrotask API
    /// https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
    pub unsafe fn GlobalQueueMicrotask(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Implements the HTML queueMicrotask API
        // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
        rt::object!(assembler = GlobalQueueMicrotaskAssembler::construct(state));
        state.set_initial_debug_information(
            c"GlobalQueueMicrotask".p(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".p(),
            949,
        );
        assembler.emit_builtin_prolog(builtin::GlobalQueueMicrotask);
        assembler.generate_global_queue_microtask_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalQueueMicrotaskAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

rt::derives!(GlobalQueueMicrotaskAssembler, base: MicrotaskQueueBuiltinsAssembler);

impl GlobalQueueMicrotaskAssembler {
    pub unsafe fn generate_global_queue_microtask_impl(&self) {
        let callback = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53::Callback,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_128_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1644_VALUE.p() }),
        );
        rt::object!(
            callback_is_not_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(callback))),
            callback_is_not_callable,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_callable(cast!(self, callback, Object, HeapObject))),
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
            callback_has_no_context =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let callback_context =
            self.get_creation_context(cast!(self, callback, Object, JSReceiver), callback_has_no_context);
        let microtask = TNode::<CallableTask>::unchecked_cast(
            self.allocate_in_new_space_i32(
                size_of::<CallableTask>() as i32,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            )
            .to_node_ptr(),
        );
        self.store_map_no_write_barrier(
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            RootIndex::CallableTaskMap,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            offset_of!(CallableTask, base.continuation_preserved_embedder_data) as i32,
            self.get_continuation_preserved_embedder_data(),
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            offset_of!(CallableTask, callable) as i32,
            callback,
        );
        self.store_object_field_no_write_barrier_i32::<NativeContext, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::<HeapObject>::from_t_node_callable_task(microtask),
            offset_of!(CallableTask, context) as i32,
            callback_context,
        );
        // TODO(leszeks): Tailcall this builtin, which would require the right
        // argument teardown.
        self.return_(self.call_builtin_with_arg::<Object, CallableTask>(
            builtin::EnqueueMicrotask,
            TNode::from_t_node_context(context),
            microtask,
        ));
        self.bind(callback_is_not_callable);
        self.throw_type_error_object(
            context,
            MessageTemplate::NotCallable,
            optional_3::from_value_2(callback),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(callback_has_no_context);
        // Callables should always have a creation context.
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        MicrotaskQueueBuiltinsAssembler::construct(self, state);
        // Implements the HTML queueMicrotask API
        // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Implements the HTML queueMicrotask API
        // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#microtask-queuing
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for GlobalQueueMicrotaskAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalQueueMicrotaskAssembler) { GlobalQueueMicrotaskAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn RunMicrotasks(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = RunMicrotasksAssembler::construct(state));
        state.set_initial_debug_information(
            c"RunMicrotasks".p(),
            c"../../src/builtins/builtins-microtask-queue-gen.cc".p(),
            991,
        );
        assembler.emit_builtin_prolog(builtin::RunMicrotasks);
        assembler.generate_run_microtasks_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunMicrotasksAssembler {
    pub base: MicrotaskQueueBuiltinsAssembler,
}

rt::derives!(RunMicrotasksAssembler, base: MicrotaskQueueBuiltinsAssembler);

impl RunMicrotasksAssembler {
    pub unsafe fn generate_run_microtasks_impl(&self) {
        // Load the current context from the isolate.
        let current_context = self.get_current_context();
        let baseline_entered_context_count = self.get_entered_context_count();
        let microtask_queue = self.unchecked_parameter(RunMicrotasksDescriptorParameterIndices::MicrotaskQueue);
        rt::object!(
            loop_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        let size = self.get_microtask_queue_size(microtask_queue);
        // Exit if the queue is empty.
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_int_ptr_t(size),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            done,
            GotoHint::None,
        );
        let ring_buffer = self.get_microtask_ring_buffer(microtask_queue);
        let capacity = self.get_microtask_queue_capacity(microtask_queue);
        let start = self.get_microtask_queue_start(microtask_queue);
        let offset = self.calculate_ring_buffer_start_offset_without_capacity_mask(start);
        let microtask_pointer = self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            ring_buffer.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(offset),
        );
        let microtask = cast!(
            self,
            self.bitcast_word_to_tagged(TNode::<WordT>::from_t_node_raw_ptr_t(microtask_pointer)),
            Object,
            Microtask
        );
        let new_size = self.int_ptr_sub(size, self.int_ptr_constant(1));
        let new_start = self.word_and(
            self.int_ptr_add(start, self.int_ptr_constant(1)),
            self.int_ptr_sub(capacity, self.int_ptr_constant(1)),
        );
        // Remove |microtask| from |ring_buffer| before running it, since its
        // invocation may add another microtask into |ring_buffer|.
        self.set_microtask_queue_size(microtask_queue, new_size);
        self.set_microtask_queue_start(microtask_queue, new_start);
        self.run_single_microtask(current_context, baseline_entered_context_count, microtask);
        self.increment_finished_microtask_count(microtask_queue);
        self.goto(loop_);
        self.bind(done);
        // Reset the "current microtask" on the isolate.
        self.store_root(RootIndex::CurrentMicrotask, TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        // Restore the original context and rewind.
        self.rewind_entered_context(baseline_entered_context_count);
        self.set_current_context(current_context);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        MicrotaskQueueBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: RunMicrotasksDescriptorParameterIndices) -> TNode<RawPtrT> {
        CodeAssembler::unchecked_parameter::<RawPtrT>(self, index as i32)
    }
}

impl rt::Destroy for RunMicrotasksAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunMicrotasksAssembler) { RunMicrotasksAssembler::destroy(&*this) }
}
