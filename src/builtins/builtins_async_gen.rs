// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-gen.cc, src/builtins/builtins-async-gen.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_23;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::utility::{PairJSFunctionTNode, make_pair};
use crate::src::base::bit_field::{BitFieldBool28, BitFieldBool3U32, BitFieldPromiseState};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50;
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1511_VALUE, SOURCE_LOCATION_IMPL_1696_VALUE, SOURCE_LOCATION_IMPL_1719_VALUE,
    SOURCE_LOCATION_IMPL_350_VALUE, SOURCE_LOCATION_IMPL_504_VALUE, SOURCE_LOCATION_IMPL_578_VALUE,
    SOURCE_LOCATION_IMPL_990_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION;
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::bind_2;
use crate::src::codegen::tnode::{
    IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf,
    PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Word32T,
};
use crate::src::common::globals::{BranchHint, GotoHint, int31_t};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    TypedCodeAssemblerVariable, cast_4,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{AsyncResumeTask, ObjectTraitsAsyncResumeTask, ObjectTraitsMicrotask};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncBuiltinsAssembler {
    pub base: PromiseBuiltinsAssembler,
}

impl AsyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PromiseBuiltinsAssembler::destroy(this as *mut PromiseBuiltinsAssembler); }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AwaitBehavior {
    Normal = 0,
    ResumeOnly = 1,
}

impl AsyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        PromiseBuiltinsAssembler::construct(this as *mut PromiseBuiltinsAssembler, state);
    }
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
        this: *mut Self,
        native_context: TNode<NativeContext>,
        generator: TNode<JSGeneratorObject>,
    ) -> TNode<Context> {
        let await_context = CodeAssembler::unchecked_cast_t_node::<HeapObject, Context>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::allocate_in_new_space_i32(
                &raw mut (*this).base.base,
                AWAIT_CONTEXT_SIZE,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ),
        );
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::AWAIT_CONTEXT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::store_map_no_write_barrier_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_context(await_context),
            map,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_context(await_context),
            offset_of!(Context, length) as i32,
            CodeAssembler::smi_constant_context_field(
                &raw mut (*this).base.base.base_code_assembler,
                ContextField::MIN_CONTEXT_EXTENDED_SLOTS,
            ),
        );
        let empty_scope_info = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::SCOPE_INFO_INDEX as i32,
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            &raw mut (*this).base.base,
            await_context,
            ContextField::SCOPE_INFO_INDEX as i32,
            empty_scope_info,
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            &raw mut (*this).base.base,
            await_context,
            ContextField::PREVIOUS_INDEX as i32,
            TNode::<Object>::from_t_node_native_context(native_context),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            &raw mut (*this).base.base,
            await_context,
            ContextField::EXTENSION_INDEX as i32,
            TNode::<Object>::from_t_node_js_generator_object(generator),
        );
        await_context
    }
}

pub const AWAIT_CONTEXT_SIZE: i32 = 20;

impl AsyncBuiltinsAssembler {
    pub unsafe fn await_(
        this: *mut Self,
        context: TNode<Context>,
        mut generator: TNode<JSGeneratorObject>,
        value: TNode<UnionHeapNumberBigInt>,
        outer_promise: TNode<JSPromise>,
        mut on_resolve_sfi: RootIndex,
        mut on_reject_sfi: RootIndex,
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
        {
            rt::temp!(t, function_23);
            Self::await_fn(
                this,
                context,
                generator,
                value,
                outer_promise,
                {
                    function_23::construct_2::<AwaitClosure>(
                        t.p(),
                        AwaitClosure {
                            this_: this,
                            generator: &raw mut generator,
                            on_resolve_sfi: &raw mut on_resolve_sfi,
                            on_reject_sfi: &raw mut on_reject_sfi,
                        },
                    );
                    t.live()
                },
                await_behavior,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitClosure {
    pub this_: *mut AsyncBuiltinsAssembler,
    pub generator: *mut TNode<JSGeneratorObject>,
    pub on_resolve_sfi: *mut RootIndex,
    pub on_reject_sfi: *mut RootIndex,
}

impl AwaitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> PairJSFunctionTNode {
        let await_context =
            AsyncBuiltinsAssembler::allocate_await_context((*this).this_, native_context, *(*this).generator);
        let on_resolve = CodeStubAssembler::allocate_root_function_with_context_root_index(
            &raw mut (*(*this).this_).base.base,
            *(*this).on_resolve_sfi,
            await_context,
            optional::<TNode<NativeContext>>::from_v_ref(native_context),
        );
        let on_reject = CodeStubAssembler::allocate_root_function_with_context_root_index(
            &raw mut (*(*this).this_).base.base,
            *(*this).on_reject_sfi,
            await_context,
            optional::<TNode<NativeContext>>::from_v_ref(native_context),
        );
        make_pair::<TNode<JSFunction>, TNode<JSFunction>>(on_resolve, on_reject)
    }
}

impl Call<TNode<NativeContext>, PairJSFunctionTNode, 0, (), 0> for AwaitClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> PairJSFunctionTNode {
        AwaitClosure::call(this, native_context)
    }
}

impl AsyncBuiltinsAssembler {
    /// Branches to |if_non_thenable| when |value| is guaranteed not to have a
    /// "then" property and no promise hooks/debug are active. Falls through to
    /// |if_slow| otherwise. Used to gate fast paths that skip promise/closure
    /// allocation for non-thenable awaited/yielded values.
    pub unsafe fn branch_if_non_thenable(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        if_non_thenable: *mut CodeAssemblerLabel,
        if_slow: *mut CodeAssemblerLabel,
    ) {
        // Fast-check that no promise hooks or debug machinery is active.
        let promise_hook_flags = CodeStubAssembler::promise_hook_flags(&raw mut (*this).base.base);
        CodeAssembler::goto_if(&raw mut (*this).base.base.base_code_assembler, TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(&raw mut (*this).base.base, promise_hook_flags)), if_slow, GotoHint::None);
        // Non-JSReceiver values (Smis, strings, etc.) are guaranteed non-thenable
        // per ECMA-262 CreateResolvingFunctions step 2.d.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            if_non_thenable,
            GotoHint::None,
        );
        let value_heap_object = cast_4!(this, value);
        let value_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, value_heap_object);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_map(
                &raw mut (*this).base.base,
                value_map,
            )),
            if_non_thenable,
            GotoHint::None,
        );
        // JSReceiver: "then" is an interesting property, so the map's
        // may_have_interesting_properties bit tells us whether the object could
        // have a "then" own property. When the bit is not set, we know:
        // - No named interceptors (cuts off proxies, API objects)
        // - Not a dictionary-mode object
        // - No access checks needed
        // - No "then" in own descriptors
        // We still need to verify the prototype chain doesn't have "then".
        let bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, value_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool28::MASK_BOOL }>(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(bit_field3),
            )),
            if_slow,
            GotoHint::None,
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let object_prototype = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as i32,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                    &raw mut (*this).base.base,
                    value_map,
                )),
                TNode::<UnionObject>::from_t_node_object(object_prototype),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_350_VALUE.p() }),
            )),
            if_slow,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_promise_then_protector_cell_invalid(
                &raw mut (*this).base.base,
            )),
            if_slow,
            if_non_thenable,
            BranchHint::None,
        );
    }

    /// Allocates an AsyncResumeTask, stores all fields, and enqueues it on
    /// the microtask queue.  Used by both async generator yield and async
    /// function await fast paths.
    pub unsafe fn enqueue_async_resume_task(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        generator: TNode<JSGeneratorObject>,
        value: TNode<Object>,
        kind: i32,
    ) {
        let task = CodeStubAssembler::allocate_i32(
            &raw mut (*this).base.base,
            size_of::<AsyncResumeTask>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier(&raw mut (*this).base.base, task, RootIndex::AsyncResumeTaskMap);
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base.base,
            task,
            ObjectTraitsMicrotask::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET,
            CodeStubAssembler::get_continuation_preserved_embedder_data(&raw mut (*this).base.base),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSGeneratorObject,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(&raw mut (*this).base.base, task, ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET, generator);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            task,
            ObjectTraitsAsyncResumeTask::VALUE_OFFSET,
            value,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            task,
            ObjectTraitsAsyncResumeTask::KIND_OFFSET,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, kind),
        );
        CodeAssembler::call_builtin_object::<HeapObject>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::EnqueueMicrotask,
            TNode::<Object>::from_t_node_native_context(native_context),
            task,
        );
    }

    /// Perform steps to resume generator after `value` is resolved.
    /// Returns the Promise-wrapped `value`.
    pub unsafe fn await_fn(
        this: *mut Self,
        context: TNode<Context>,
        generator: TNode<JSGeneratorObject>,
        mut value: TNode<UnionHeapNumberBigInt>,
        outer_promise: TNode<JSPromise>,
        get_closures: *const function_23,
        await_behavior: AwaitBehavior,
    ) -> TNode<Object> {
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let promise_hook_flags = CodeStubAssembler::promise_hook_flags(&raw mut (*this).base.base);
        let has_instrumentation = CodeStubAssembler::is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(&raw mut (*this).base.base, promise_hook_flags);
        let mut bypass_closures = CodeAssembler::int32_false_constant(&raw mut (*this).base.base.base_code_assembler);
        if matches!(await_behavior, AwaitBehavior::ResumeOnly) {
            bypass_closures = CodeAssembler::word32_binary_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node(has_instrumentation),
            );
        }
        // Fast path for non-thenable values: skip creating a wrapper promise and
        // directly enqueue a microtask that will call the resolve handler.
        rt::object!(
            if_non_thenable_fast_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_thenable_slow_path = CodeAssemblerLabel::construct(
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
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        Self::branch_if_non_thenable(
            this,
            context,
            TNode::<Object>::from_t_node_js_any(value),
            if_non_thenable_fast_path,
            if_thenable_slow_path,
        );
        bind_2!(this, if_non_thenable_fast_path);
        {
            rt::object!(
                if_bypass_non_thenable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_normal_non_thenable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                non_thenable_done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(bypass_closures),
                if_bypass_non_thenable,
                if_normal_non_thenable,
                BranchHint::None,
            );
            bind_2!(this, if_bypass_non_thenable);
            CodeAssembler::call_builtin_t_node_object::<
                UnionHeapNumberBigInt,
                JSGeneratorObject,
                ReadOnly<Undefined>,
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::AsyncAwaitNonThenableFastPath,
                TNode::<Object>::from_t_node_native_context(native_context),
                value,
                generator,
                CodeStubAssembler::undefined_constant(&raw mut (*this).base.base),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, non_thenable_done);
            bind_2!(this, if_normal_non_thenable);
            let closures = function_23::call_2(get_closures, native_context);
            CodeAssembler::call_builtin_t_node_object::<UnionHeapNumberBigInt, JSFunction, ReadOnly<Undefined>, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::AsyncAwaitNonThenableFastPath,
                TNode::<Object>::from_t_node_native_context(native_context),
                value,
                closures.first,
                CodeStubAssembler::undefined_constant(&raw mut (*this).base.base),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, non_thenable_done);
            bind_2!(this, non_thenable_done);
            // Return undefined - the caller will handle the actual return value.
            // This matches what perform_promise_then returns for the throwaway promise.
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        }
        bind_2!(this, if_thenable_slow_path);
        // We do the `promise_resolve(%Promise%,value)` avoiding to unnecessarily
        // create wrapper promises. Now if {value} is already a promise with the
        // intrinsics %Promise% constructor as its "constructor", we don't need
        // to allocate the wrapper promise.
        {
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
                var_value = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
                >(value, &raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                if_slow_path = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_slow_constructor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_js_any(value),
                )),
                if_slow_path,
                GotoHint::None,
            );
            let value_object = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    value,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let value_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_any_not_smi(value_object),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_promise_map(
                    &raw mut (*this).base.base,
                    value_map,
                )),
                if_slow_path,
                GotoHint::None,
            );
            // We can skip the "constructor" lookup on {value} if it's [[Prototype]]
            // is the (initial) Promise.prototype and the @@species protector is
            // intact, as that guards the lookup path for "constructor" on
            // JSPromise instances which have the (initial) Promise.prototype.
            let promise_prototype = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::PROMISE_PROTOTYPE_INDEX as i32,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                        &raw mut (*this).base.base,
                        value_map,
                    )),
                    TNode::<UnionObject>::from_t_node_object(promise_prototype),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1719_VALUE.p() }),
                )),
                if_slow_constructor,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_promise_species_protector_cell_invalid(
                    &raw mut (*this).base.base,
                )),
                if_slow_constructor,
                if_done,
                BranchHint::None,
            );
            // At this point, {value} doesn't have the initial promise prototype or
            // the promise @@species protector was invalidated, but {value} could still
            // have the %Promise% as its "constructor", so we need to check that as
            // well.
            bind_2!(this, if_slow_constructor);
            let value_constructor = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                &raw mut (*this).base.base,
                context,
                value,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::constructor_string(
                    Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler))
                        as *mut FactoryBase<Factory>,
                )),
            ));
            let promise_function = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::PROMISE_FUNCTION_INDEX as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_object(value_constructor),
                    TNode::<UnionObject>::from_t_node_object(promise_function),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1696_VALUE.p() }),
                )),
                if_done,
                if_slow_path,
                BranchHint::None,
            );
            bind_2!(this, if_slow_path);
            // We need to mark the {value} wrapper as having {outer_promise}
            // as its parent, which is why we need to inline a good chunk of
            // logic from the `promise_resolve` builtin here.
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                var_value,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_promise(
                    TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        TNode::<Context>::from_t_node_native_context(native_context),
                        TNode::<Object>::from_t_node_js_promise(outer_promise),
                    ),
                ),
            );
            CodeAssembler::call_builtin::<UnionHeapNumberBigInt, UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::ResolvePromise,
                TNode::<Object>::from_t_node_native_context(native_context),
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_value),
                value,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_done);
            bind_2!(this, if_done);
            value = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_value);
        }
        // Get or allocate resolve and reject handlers conditionally.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_on_resolve = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_generator_object(generator),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_on_reject = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_generator_object(generator),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            if_load_closures = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_load_closures_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(bypass_closures),
            if_load_closures_done,
            if_load_closures,
            BranchHint::None,
        );
        bind_2!(this, if_load_closures);
        let closures = function_23::call_2(get_closures, native_context);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_on_resolve,
            TNode::<Object>::from_t_node_js_function(closures.first),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_on_reject,
            TNode::<Object>::from_t_node_js_function(closures.second),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_load_closures_done);
        bind_2!(this, if_load_closures_done);
        // Deal with PromiseHooks and debug support in the runtime. This
        // also allocates the throwaway promise, which is only needed in
        // case of PromiseHooks or debugging.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_throwaway = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    &raw mut (*this).base.base
                )),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            if_instrumentation = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_instrumentation_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_instrumentation),
            if_instrumentation,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_instrumentation_done);
        bind_2!(this, if_instrumentation);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_throwaway,
            CodeAssembler::call_runtime_object_function_id_t_node::<UnionHeapNumberBigInt, JSPromise, JSGeneratorObject>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::DebugAsyncFunctionSuspended,
                TNode::<Object>::from_t_node_native_context(native_context),
                value,
                outer_promise,
                TypedCodeAssemblerVariable::<Object>::value(var_on_reject),
                generator,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_instrumentation_done);
        bind_2!(this, if_instrumentation_done);
        // Fast-path: if outer promise hooks are disabled, and value is a fulfilled
        // JSPromise, we can skip perform_promise_then and directly enqueue a Fulfill
        // reaction job.
        rt::object!(
            if_perform_promise_then = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<Object>::value(var_throwaway),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_990_VALUE.p() }),
            )),
            if_perform_promise_then,
            GotoHint::None,
        );
        let js_promise = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_promise_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                value,
                rt::EMPTY.as_ptr(),
            ),
        );
        let promise_flags = CodeStubAssembler::smi_to_int32(
            &raw mut (*this).base.base,
            CodeStubAssembler::load_object_field_smi(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_promise(js_promise),
                offset_of!(JSPromise, flags) as i32,
            ),
        );
        let status = CodeAssembler::word32_and(
            &raw mut (*this).base.base.base_code_assembler,
            promise_flags,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                BitFieldPromiseState::MASK_PROMISE_STATE as i32,
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(status),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    PromiseState::Fulfilled as i32,
                )),
            )),
            if_perform_promise_then,
            GotoHint::None,
        );
        // Mark the promise as handled.
        let new_flags = CodeAssembler::word32_or(
            &raw mut (*this).base.base.base_code_assembler,
            promise_flags,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                BitFieldBool3U32::MASK_BOOL as i32,
            ),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
            CodeStubAssembler::smi_from_int32(&raw mut (*this).base.base, new_flags),
        );
        // Extract the fulfilled value.
        let fulfilled_value = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, reactions_or_result) as i32,
        );
        // Enqueue the reaction job natively.
        CodeAssembler::call_builtin_t_node_object::<Object, Object, ReadOnly<Undefined>, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::AsyncAwaitNonThenableFastPath,
            TNode::<Object>::from_t_node_native_context(native_context),
            fulfilled_value,
            TypedCodeAssemblerVariable::<Object>::value(var_on_resolve),
            CodeStubAssembler::undefined_constant(&raw mut (*this).base.base),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, if_perform_promise_then);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_builtin_t_node_builtin::<UnionHeapNumberBigInt, Object, Object, Object, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::PerformPromiseThen,
                TNode::<Object>::from_t_node_native_context(native_context),
                value,
                TypedCodeAssemblerVariable::<Object>::value(var_on_resolve),
                TypedCodeAssemblerVariable::<Object>::value(var_on_reject),
                TypedCodeAssemblerVariable::<Object>::value(var_throwaway),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    /// Optimized Await for async functions that lazily allocates closures on
    /// first await and reuses them for subsequent awaits. This avoids per-await
    /// allocation of the context and closures, and saves memory for async
    /// functions that never suspend.
    pub unsafe fn await_with_reusable_closures(
        this: *mut Self,
        context: TNode<Context>,
        mut async_function_object: TNode<JSAsyncFunctionObject>,
        value: TNode<UnionHeapNumberBigInt>,
        outer_promise: TNode<JSPromise>,
    ) -> TNode<Object> {
        rt::temp!(t, function_23);
        Self::await_fn(
            this,
            context,
            TNode::<JSGeneratorObject>::from_t_node_js_async_function_object(async_function_object),
            value,
            outer_promise,
            {
                function_23::construct_2::<AwaitWithReusableClosuresClosure>(
                    t.p(),
                    AwaitWithReusableClosuresClosure {
                        this_: this,
                        async_function_object: &raw mut async_function_object,
                    },
                );
                t.live()
            },
            AwaitBehavior::Normal,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitWithReusableClosuresClosure {
    /// Lazily allocate closures on first await, then reuse them for
    /// subsequent awaits.
    pub this_: *mut AsyncBuiltinsAssembler,
    pub async_function_object: *mut TNode<JSAsyncFunctionObject>,
}

impl AwaitWithReusableClosuresClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> PairJSFunctionTNode {
        // Lazily allocate closures on first await, then reuse them for
        // subsequent awaits.
        rt::object!(
            TypedCodeAssemblerVariable<JSFunction>,
            var_on_resolve = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
            >(&raw mut (*(*this).this_).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSFunction>,
            var_on_reject = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
            >(&raw mut (*(*this).this_).base.base.base_code_assembler)
        );
        rt::object!(
            closures_ready = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            allocate_closures = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let maybe_resolve = CodeStubAssembler::load_object_field_heap_object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*(*this).this_).base.base,
                TNode::<Object>::from_t_node_heap_object(maybe_resolve),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_504_VALUE.p() }),
            )),
            allocate_closures,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<JSFunction>::assign(
            var_on_resolve,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                maybe_resolve,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<JSFunction>::assign(
            var_on_reject,
            CodeStubAssembler::load_object_field_js_function(
                &raw mut (*(*this).this_).base.base,
                TNode::<HeapObject>::from_t_node_js_async_function_object(*(*this).async_function_object),
                offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
            ),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base_code_assembler, closures_ready);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, allocate_closures);
        let await_context = AsyncBuiltinsAssembler::allocate_await_context(
            (*this).this_,
            native_context,
            TNode::<JSGeneratorObject>::from_t_node_js_async_function_object(*(*this).async_function_object),
        );
        let resolve_closure = CodeStubAssembler::allocate_root_function_with_context_root_index(
            &raw mut (*(*this).this_).base.base,
            RootIndex::AsyncFunctionAwaitResolveClosureSharedFun,
            await_context,
            optional::<TNode<NativeContext>>::from_v_ref(native_context),
        );
        let reject_closure = CodeStubAssembler::allocate_root_function_with_context_root_index(
            &raw mut (*(*this).this_).base.base,
            RootIndex::AsyncFunctionAwaitRejectClosureSharedFun,
            await_context,
            optional::<TNode<NativeContext>>::from_v_ref(native_context),
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
            TNode::<Object>::from_t_node_js_function(resolve_closure),
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
            TNode::<Object>::from_t_node_js_function(reject_closure),
        );
        TypedCodeAssemblerVariable::<JSFunction>::assign(var_on_resolve, resolve_closure);
        TypedCodeAssemblerVariable::<JSFunction>::assign(var_on_reject, reject_closure);
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base_code_assembler, closures_ready);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, closures_ready);
        make_pair::<TNode<JSFunction>, TNode<JSFunction>>(
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_resolve),
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_reject),
        )
    }
}

impl Call<TNode<NativeContext>, PairJSFunctionTNode, 0, (), 0> for AwaitWithReusableClosuresClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> PairJSFunctionTNode {
        AwaitWithReusableClosuresClosure::call(this, native_context)
    }
}

impl AsyncBuiltinsAssembler {
    /// Return a new built-in function object as defined in
    /// Async Iterator Value Unwrap Functions
    pub unsafe fn create_unwrap_closure(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        done: TNode<Boolean>,
    ) -> TNode<JSFunction> {
        let closure_context = Self::allocate_async_iterator_value_unwrap_context(this, native_context, done);
        CodeStubAssembler::allocate_root_function_with_context_root_index(
            &raw mut (*this).base.base,
            RootIndex::AsyncIteratorValueUnwrapSharedFun,
            closure_context,
            optional::<TNode<NativeContext>>::from_v_ref(native_context),
        )
    }

    pub unsafe fn allocate_async_iterator_value_unwrap_context(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        done: TNode<Boolean>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            native_context,
            int31_t::new(ValueUnwrapContext::LENGTH as i32),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            &raw mut (*this).base.base,
            context,
            ValueUnwrapContext::DONE_SLOT as i32,
            TNode::<Object>::from_t_node_boolean(done),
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

impl AsyncIteratorValueUnwrapAssembler {
    pub unsafe fn generate_async_iterator_value_unwrap_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1511_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_578_VALUE.p() }),
        );
        let done = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
            context,
            ValueUnwrapContext::DONE_SLOT as i32,
        );
        let unwrapped_value = CodeAssembler::call_builtin::<Object, Object, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::CreateIterResultObject,
            TNode::<Object>::from_t_node_context(context),
            value,
            done,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base.base_code_assembler, unwrapped_value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AsyncBuiltinsAssembler::destroy(this as *mut AsyncBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn AsyncIteratorValueUnwrap(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        rt::object!(assembler = AsyncIteratorValueUnwrapAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncIteratorValueUnwrap".as_ptr(),
            c"../../src/builtins/builtins-async-gen.cc".as_ptr(),
            402,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::AsyncIteratorValueUnwrap);
        AsyncIteratorValueUnwrapAssembler::generate_async_iterator_value_unwrap_impl(assembler);
    }
}

impl AsyncIteratorValueUnwrapAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::construct(this as *mut AsyncBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncIteratorValueUnwrapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncIteratorValueUnwrapAssembler) { AsyncIteratorValueUnwrapAssembler::destroy(this) }
}
