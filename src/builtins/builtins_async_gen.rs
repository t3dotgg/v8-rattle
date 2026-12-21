// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-gen.cc, src/builtins/builtins-async-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_13;
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50;
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1383_VALUE, SOURCE_LOCATION_IMPL_1691_VALUE, SOURCE_LOCATION_IMPL_326_VALUE,
    SOURCE_LOCATION_IMPL_481_VALUE, SOURCE_LOCATION_IMPL_718_VALUE, SOURCE_LOCATION_IMPL_767_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION;
use crate::src::codegen::code_stub_assembler::AllocationFlag;
use crate::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf,
    MachineTypeOfHeapObject, MachineTypeOfSmi, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
};
use crate::src::common::globals::{BranchHint, GotoHint, int31_t};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::fixed_array::{ELEMENT_SIZE, FixedArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{AsyncResumeTask, Microtask, ObjectTraitsAsyncResumeTask, ObjectTraitsMicrotask};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, JSAnyNotSmi};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncBuiltinsAssembler {
    pub base: PromiseBuiltinsAssembler,
}

rt::derives!(AsyncBuiltinsAssembler, base: PromiseBuiltinsAssembler);

impl AsyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { PromiseBuiltinsAssembler::destroy(self); }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AwaitBehavior {
    Normal = 0,
    ResumeOnly = 1,
}

impl AsyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { PromiseBuiltinsAssembler::construct(self, state); }
}

/// Describe fields of Context associated with the AsyncIterator unwrap closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueUnwrapContext {
    pub _empty: u8,
}

pub type ValueUnwrapContextFields = u32;
impl ValueUnwrapContext {
    pub const DONE_SLOT: ValueUnwrapContextFields = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const LENGTH: ValueUnwrapContextFields = Self::DONE_SLOT + 1;
}

impl AsyncBuiltinsAssembler {
    /// Allocates an await context that stores the generator as extension.
    pub unsafe fn allocate_await_context(
        &self,
        native_context: TNode<NativeContext>,
        generator: TNode<JSGeneratorObject>,
    ) -> TNode<Context> {
        let await_context = self.unchecked_cast_t_node::<Context, HeapObject>(self.allocate_in_new_space_i32(
            AWAIT_CONTEXT_SIZE,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        ));
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::AWAIT_CONTEXT_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        self.store_map_no_write_barrier_map(TNode::from_t_node_context(await_context), map);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_context(await_context),
            offset_of!(Context, length) as i32,
            self.smi_constant_context_field(ContextField::MIN_CONTEXT_EXTENDED_SLOTS),
        );
        let empty_scope_info = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::SCOPE_INFO_INDEX as i32,
        );
        self.store_context_element_no_write_barrier(
            await_context,
            ContextField::SCOPE_INFO_INDEX as i32,
            empty_scope_info,
        );
        self.store_context_element_no_write_barrier(
            await_context,
            ContextField::PREVIOUS_INDEX as i32,
            TNode::from_t_node_native_context(native_context),
        );
        self.store_context_element_no_write_barrier(
            await_context,
            ContextField::EXTENSION_INDEX as i32,
            TNode::from_t_node_js_generator_object(generator),
        );
        await_context
    }
}

pub const AWAIT_CONTEXT_SIZE: i32 = offset_of!(FixedArray, flexible_array_member_data) as i32
    + ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 * ELEMENT_SIZE;

impl AsyncBuiltinsAssembler {
    pub unsafe fn await_(
        &self,
        context: TNode<Context>,
        generator: TNode<JSGeneratorObject>,
        value: TNode<JSAny>,
        outer_promise: TNode<JSPromise>,
        on_resolve_sfi: RootIndex,
        on_reject_sfi: RootIndex,
    ) -> TNode<Object> {
        let await_behavior: AwaitBehavior = if matches!(
            on_resolve_sfi,
            RootIndex::AsyncFunctionAwaitResolveClosureSharedFun
                | RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun
        ) {
            AwaitBehavior::ResumeOnly
        } else {
            AwaitBehavior::Normal
        };
        self.await_fn(
            context,
            generator,
            value,
            outer_promise,
            Ptr::to(
                &mut rt::scoped::<function_13>(rt::function!(
                    move |native_context: *mut TNode<NativeContext>| -> pair<TNode<JSFunction>, TNode<JSFunction>> {
                        let native_context = *native_context;
                        let await_context = self.allocate_await_context(native_context, generator);
                        let on_resolve = self.allocate_root_function_with_context_root_index(
                            on_resolve_sfi,
                            await_context,
                            optional_3::from_value_2(native_context),
                        );
                        let on_reject = self.allocate_root_function_with_context_root_index(
                            on_reject_sfi,
                            await_context,
                            optional_3::from_value_2(native_context),
                        );
                        make_pair::<
                            Ptr<TNode<JSFunction>>,
                            Ptr<TNode<JSFunction>>,
                            _,
                            _,
                            TNode<JSFunction>,
                            TNode<JSFunction>,
                        >(on_resolve, on_reject)
                    }
                ))
                .0,
            ),
            await_behavior,
        )
    }

    /// Branches to |if_non_thenable| when |value| is guaranteed not to have a
    /// "then" property and no promise hooks/debug are active. Falls through to
    /// |if_slow| otherwise. Used to gate fast paths that skip promise/closure
    /// allocation for non-thenable awaited/yielded values.
    pub unsafe fn branch_if_non_thenable(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        if_non_thenable: Ptr<CodeAssemblerLabel>,
        if_slow: Ptr<CodeAssemblerLabel>,
    ) {
        // Fast-check that no promise hooks or debug machinery is active.
        let promise_hook_flags = self.promise_hook_flags();
        self.goto_if(
            TNode::from_t_node(
                self.is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(
                    promise_hook_flags,
                ),
            ),
            if_slow,
            GotoHint::None,
        );
        // Non-JSReceiver values (Smis, strings, etc.) are guaranteed non-thenable
        // per ECMA-262 CreateResolvingFunctions step 2.d.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            if_non_thenable,
            GotoHint::None,
        );
        let value_heap_object = cast!(self, value, Object, HeapObject);
        let value_map = self.load_map(value_heap_object);
        self.goto_if_not(TNode::from_t_node(self.is_js_receiver_map(value_map)), if_non_thenable, GotoHint::None);
        // promise_resolve doesn't look for "then" if the value is a promise.
        self.goto_if(TNode::from_t_node(self.is_js_promise_map(value_map)), if_slow, GotoHint::None);
        // JSReceiver: "then" is an interesting property, so the maps of the object
        // and of its prototypes tell us whether there could be a "then" property.
        // When none of them has the may_have_interesting_properties bit set, we know:
        // - No named interceptors (cuts off proxies, API objects)
        // - No access checks needed
        // - No "then" in own descriptors or dictionaries
        self.branch_if_may_have_interesting_properties(
            cast!(self, value_heap_object, HeapObject, JSReceiver),
            value_map,
            if_slow,
            if_non_thenable,
        );
    }

    /// Allocates an AsyncResumeTask, stores all fields, and enqueues it on
    /// the microtask queue.  Used by both async generator yield and async
    /// function await fast paths.
    pub unsafe fn enqueue_async_resume_task(
        &self,
        native_context: TNode<NativeContext>,
        generator: TNode<JSGeneratorObject>,
        value: TNode<Object>,
        kind: i32,
    ) {
        let task = self.allocate_i32(
            size_of::<AsyncResumeTask>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.store_map_no_write_barrier(task, RootIndex::AsyncResumeTaskMap);
        self.store_object_field_object(
            task,
            ObjectTraitsMicrotask::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET,
            self.get_continuation_preserved_embedder_data(),
        );
        self.store_object_field_no_write_barrier_i32::<JSGeneratorObject, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            task,
            ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET,
            generator,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            task,
            ObjectTraitsAsyncResumeTask::VALUE_OFFSET,
            value,
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            task,
            ObjectTraitsAsyncResumeTask::KIND_OFFSET,
            self.smi_constant_i32(kind),
        );
        self.enqueue_microtask_inline(native_context, cast!(self, task, HeapObject, Microtask));
    }

    /// Perform steps to resume generator after `value` is resolved.
    /// Returns the Promise-wrapped `value`.
    pub unsafe fn await_fn(
        &self,
        context: TNode<Context>,
        generator: TNode<JSGeneratorObject>,
        mut value: TNode<JSAny>,
        outer_promise: TNode<JSPromise>,
        get_closures: Ptr<function_13>,
        await_behavior: AwaitBehavior,
    ) -> TNode<Object> {
        let native_context = self.load_native_context(context);
        let promise_hook_flags = self.promise_hook_flags();
        let has_instrumentation = self
            .is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(
                promise_hook_flags,
            );
        let mut bypass_closures = self.int32_false_constant();
        if matches!(await_behavior, AwaitBehavior::ResumeOnly) {
            bypass_closures = self.word32_binary_not(TNode::from_t_node(has_instrumentation));
        }
        // Fast path for non-thenable values: skip creating a wrapper promise and
        // directly enqueue a microtask that will call the resolve handler.
        rt::object!(
            if_non_thenable_fast_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_thenable_slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        self.branch_if_non_thenable(
            context,
            TNode::from_t_node_js_any(value),
            if_non_thenable_fast_path,
            if_thenable_slow_path,
        );
        self.bind(if_non_thenable_fast_path);
        {
            rt::object!(
                if_bypass_non_thenable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_normal_non_thenable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                non_thenable_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(bypass_closures),
                if_bypass_non_thenable,
                if_normal_non_thenable,
                BranchHint::None,
            );
            self.bind(if_bypass_non_thenable);
            self.call_builtin_with_3_args::<Object, JSAny, JSGeneratorObject, ReadOnly<Undefined>>(
                builtin::AsyncAwaitNonThenableFastPath,
                TNode::from_t_node_native_context(native_context),
                value,
                generator,
                self.undefined_constant(),
            );
            self.goto(non_thenable_done);
            self.bind(if_normal_non_thenable);
            let closures = get_closures.call(native_context);
            self.call_builtin_with_3_args::<Object, JSAny, JSFunction, ReadOnly<Undefined>>(
                builtin::AsyncAwaitNonThenableFastPath,
                TNode::from_t_node_native_context(native_context),
                value,
                closures.first,
                self.undefined_constant(),
            );
            self.goto(non_thenable_done);
            self.bind(non_thenable_done);
            // Return undefined - the caller will handle the actual return value.
            // This matches what perform_promise_then returns for the throwaway promise.
            var_result.assign(TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()));
            self.goto(done);
        }
        self.bind(if_thenable_slow_path);
        // We do the `promise_resolve(%Promise%,value)` avoiding to unnecessarily
        // create wrapper promises. Now if {value} is already a promise with the
        // intrinsics %Promise% constructor as its "constructor", we don't need
        // to allocate the wrapper promise.
        {
            rt::object!(
                TypedCodeAssemblerVariable<JSAny>,
                var_value = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
                >(value, self.base_code_assembler.p())
            );
            rt::object!(
                if_slow_path =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_slow_constructor =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(value))),
                if_slow_path,
                GotoHint::None,
            );
            let value_object = cast!(self, value, JSAny, JSAnyNotSmi);
            let value_map = self.load_map(TNode::from_t_node_js_any_not_smi(value_object));
            self.goto_if_not(TNode::from_t_node(self.is_js_promise_map(value_map)), if_slow_path, GotoHint::None);
            // We can skip the "constructor" lookup on {value} if it's [[Prototype]]
            // is the (initial) Promise.prototype and the @@species protector is
            // intact, as that guards the lookup path for "constructor" on
            // JSPromise instances which have the (initial) Promise.prototype.
            let promise_prototype = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROMISE_PROTOTYPE_INDEX as i32,
            );
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_js_prototype(self.load_map_prototype(value_map)),
                    TNode::from_t_node_object(promise_prototype),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_767_VALUE.p() }),
                )),
                if_slow_constructor,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_promise_species_protector_cell_invalid()),
                if_slow_constructor,
                if_done,
                BranchHint::None,
            );
            // At this point, {value} doesn't have the initial promise prototype or
            // the promise @@species protector was invalidated, but {value} could still
            // have the %Promise% as its "constructor", so we need to check that as
            // well.
            self.bind(if_slow_constructor);
            let value_constructor = TNode::<Object>::from_t_node_js_any(self.get_property(
                context,
                value,
                Handle_2::from_handle(self.isolate().factory().constructor_string()),
            ));
            let promise_function = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROMISE_FUNCTION_INDEX as i32,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(value_constructor),
                    TNode::from_t_node_object(promise_function),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_326_VALUE.p() }),
                )),
                if_done,
                if_slow_path,
                BranchHint::None,
            );
            self.bind(if_slow_path);
            // We need to mark the {value} wrapper as having {outer_promise}
            // as its parent, which is why we need to inline a good chunk of
            // logic from the `promise_resolve` builtin here.
            var_value.assign(TNode::<JSAny>::from_t_node_js_promise(
                self.base_torque_generated_exported_macros_assembler.NewJSPromise(
                    TNode::from_t_node_native_context(native_context),
                    TNode::from_t_node_js_promise(outer_promise),
                ),
            ));
            self.call_builtin_with_2_args::<Object, JSAny, JSAny>(
                builtin::ResolvePromise,
                TNode::from_t_node_native_context(native_context),
                var_value.value(),
                value,
            );
            self.goto(if_done);
            self.bind(if_done);
            value = var_value.value();
        }
        // Get or allocate resolve and reject handlers conditionally.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_on_resolve = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_generator_object(generator),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_on_reject = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_generator_object(generator), self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_load_closures =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_load_closures_done =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(bypass_closures),
            if_load_closures_done,
            if_load_closures,
            BranchHint::None,
        );
        self.bind(if_load_closures);
        let closures = get_closures.call(native_context);
        var_on_resolve.assign(TNode::<Object>::from_t_node_js_function(closures.first));
        var_on_reject.assign(TNode::<Object>::from_t_node_js_function(closures.second));
        self.goto(if_load_closures_done);
        self.bind(if_load_closures_done);
        // Deal with PromiseHooks and debug support in the runtime. This
        // also allocates the throwaway promise, which is only needed in
        // case of PromiseHooks or debugging.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_throwaway = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_instrumentation =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_instrumentation_done =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(has_instrumentation), if_instrumentation, GotoHint::None);
        self.goto(if_instrumentation_done);
        self.bind(if_instrumentation);
        var_throwaway.assign(self.call_runtime_t_node_t_node::<JSAny, JSPromise, JSGeneratorObject>(
            FunctionId::DebugAsyncFunctionSuspended,
            TNode::from_t_node_native_context(native_context),
            value,
            outer_promise,
            var_on_reject.value(),
            generator,
        ));
        self.goto(if_instrumentation_done);
        self.bind(if_instrumentation_done);
        // Fast-path: if outer promise hooks are disabled, and value is a fulfilled
        // JSPromise, we can skip perform_promise_then and directly enqueue a Fulfill
        // reaction job.
        rt::object!(
            if_perform_promise_then =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_undefined(
                var_throwaway.value(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_481_VALUE.p() }),
            )),
            if_perform_promise_then,
            GotoHint::None,
        );
        let js_promise = cast!(self, value, JSAny, JSPromise);
        let promise_flags = self.smi_to_int32(self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
        ));
        let status = self
            .word32_and(promise_flags, self.int32_constant(<BitField<PromiseState, 0, 2>>::MASK_PROMISE_STATE as i32));
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(status),
                TNode::from_t_node_int32_t(self.int32_constant(PromiseState::Fulfilled as i32)),
            )),
            if_perform_promise_then,
            GotoHint::None,
        );
        // Mark the promise as handled.
        let new_flags = self.word32_or(promise_flags, self.int32_constant(<BitField<bool, 3, 1>>::MASK_BOOL as i32));
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
            self.smi_from_int32(new_flags),
        );
        // Extract the fulfilled value.
        let fulfilled_value = self.load_object_field(
            TNode::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, reactions_or_result) as i32,
        );
        // Enqueue the reaction job natively.
        self.call_builtin_with_3_args::<Object, Object, Object, ReadOnly<Undefined>>(
            builtin::AsyncAwaitNonThenableFastPath,
            TNode::from_t_node_native_context(native_context),
            fulfilled_value,
            var_on_resolve.value(),
            self.undefined_constant(),
        );
        var_result.assign(TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()));
        self.goto(done);
        self.bind(if_perform_promise_then);
        var_result.assign(self.call_builtin_with_4_args::<Object, JSAny, Object, Object, Object>(
            builtin::PerformPromiseThen,
            TNode::from_t_node_native_context(native_context),
            value,
            var_on_resolve.value(),
            var_on_reject.value(),
            var_throwaway.value(),
        ));
        self.goto(done);
        self.bind(done);
        var_result.value()
    }

    /// Optimized Await for async functions that lazily allocates closures on
    /// first await and reuses them for subsequent awaits. This avoids per-await
    /// allocation of the context and closures, and saves memory for async
    /// functions that never suspend.
    pub unsafe fn await_with_reusable_closures(
        &self,
        context: TNode<Context>,
        mut async_function_object: TNode<JSAsyncFunctionObject>,
        value: TNode<JSAny>,
        outer_promise: TNode<JSPromise>,
    ) -> TNode<Object> {
        self.await_fn(
            context,
            TNode::from_t_node_js_async_function_object(async_function_object),
            value,
            outer_promise,
            Ptr::to(
                &mut rt::scoped::<function_13>(rt::function!({
                    let async_function_object = async_function_object.p();
                    move |native_context: *mut TNode<NativeContext>| -> pair<TNode<JSFunction>, TNode<JSFunction>> {
                        let native_context = *native_context;
                        // Lazily allocate closures on first await, then reuse them for
                        // subsequent awaits.
                        rt::object!(
                            TypedCodeAssemblerVariable<JSFunction>,
                            var_on_resolve = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
                            >(self.base_code_assembler.p())
                        );
                        rt::object!(
                            TypedCodeAssemblerVariable<JSFunction>,
                            var_on_reject = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
                            >(self.base_code_assembler.p())
                        );
                        rt::object!(
                            closures_ready = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::NonDeferred
                            )
                        );
                        rt::object!(
                            allocate_closures = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::Deferred
                            )
                        );
                        let maybe_resolve = self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                            TNode::from_t_node_js_async_function_object(*async_function_object),
                            offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
                        );
                        self.goto_if(
                            TNode::from_t_node(self.is_undefined(
                                TNode::from_t_node_heap_object(maybe_resolve),
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1691_VALUE.p() }),
                            )),
                            allocate_closures,
                            GotoHint::None,
                        );
                        var_on_resolve.assign(cast!(self, maybe_resolve, HeapObject, JSFunction));
                        var_on_reject.assign(self.load_object_field_as::<JSFunction, MachineTypeOf_2<JSFunction>>(
                            TNode::from_t_node_js_async_function_object(*async_function_object),
                            offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
                        ));
                        self.goto(closures_ready);
                        self.bind(allocate_closures);
                        let await_context = self.allocate_await_context(
                            native_context,
                            TNode::from_t_node_js_async_function_object(*async_function_object),
                        );
                        let resolve_closure = self.allocate_root_function_with_context_root_index(
                            RootIndex::AsyncFunctionAwaitResolveClosureSharedFun,
                            await_context,
                            optional_3::from_value_2(native_context),
                        );
                        let reject_closure = self.allocate_root_function_with_context_root_index(
                            RootIndex::AsyncFunctionAwaitRejectClosureSharedFun,
                            await_context,
                            optional_3::from_value_2(native_context),
                        );
                        self.store_object_field_object(
                            TNode::from_t_node_js_async_function_object(*async_function_object),
                            offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
                            TNode::from_t_node_js_function(resolve_closure),
                        );
                        self.store_object_field_object(
                            TNode::from_t_node_js_async_function_object(*async_function_object),
                            offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
                            TNode::from_t_node_js_function(reject_closure),
                        );
                        var_on_resolve.assign(resolve_closure);
                        var_on_reject.assign(reject_closure);
                        self.goto(closures_ready);
                        self.bind(closures_ready);
                        make_pair::<TNode<JSFunction>, TNode<JSFunction>, _, _, TNode<JSFunction>, TNode<JSFunction>>(
                            var_on_resolve.value(),
                            var_on_reject.value(),
                        )
                    }
                }))
                .0,
            ),
            AwaitBehavior::Normal,
        )
    }

    /// Return a new built-in function object as defined in
    /// Async Iterator Value Unwrap Functions
    pub unsafe fn create_unwrap_closure(
        &self,
        native_context: TNode<NativeContext>,
        done: TNode<Boolean>,
    ) -> TNode<JSFunction> {
        let closure_context = self.allocate_async_iterator_value_unwrap_context(native_context, done);
        self.allocate_root_function_with_context_root_index(
            RootIndex::AsyncIteratorValueUnwrapSharedFun,
            closure_context,
            optional_3::from_value_2(native_context),
        )
    }

    pub unsafe fn allocate_async_iterator_value_unwrap_context(
        &self,
        native_context: TNode<NativeContext>,
        done: TNode<Boolean>,
    ) -> TNode<Context> {
        let context = self
            .base_torque_generated_exported_macros_assembler
            .AllocateSyntheticFunctionContext(native_context, int31_t::new(ValueUnwrapContext::LENGTH as i32));
        self.store_context_element_no_write_barrier(
            context,
            ValueUnwrapContext::DONE_SLOT as i32,
            TNode::from_t_node_boolean(done),
        );
        context
    }
}

/// https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncIteratorValueUnwrapAssembler {
    pub base: AsyncBuiltinsAssembler,
}

rt::derives!(AsyncIteratorValueUnwrapAssembler, base: AsyncBuiltinsAssembler);

impl AsyncIteratorValueUnwrapAssembler {
    pub unsafe fn generate_async_iterator_value_unwrap_impl(&self) {
        let value = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1383_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_718_VALUE.p() }),
        );
        let done = self
            .base_torque_generated_exported_macros_assembler
            .LoadContextElementNoCell_3(context, ValueUnwrapContext::DONE_SLOT as i32);
        let unwrapped_value = self.call_builtin_with_2_args::<Object, Object, Object>(
            builtin::CreateIterResultObject,
            TNode::from_t_node_context(context),
            value,
            done,
        );
        self.return_(unwrapped_value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncIteratorValueUnwrap(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        rt::object!(assembler = AsyncIteratorValueUnwrapAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncIteratorValueUnwrap".p(),
            c"../../src/builtins/builtins-async-gen.cc".p(),
            396,
        );
        assembler.emit_builtin_prolog(builtin::AsyncIteratorValueUnwrap);
        assembler.generate_async_iterator_value_unwrap_impl();
    }
}

impl AsyncIteratorValueUnwrapAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncIteratorValueUnwrapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncIteratorValueUnwrapAssembler) {
        AsyncIteratorValueUnwrapAssembler::destroy(&*this)
    }
}
