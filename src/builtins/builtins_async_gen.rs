// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-gen.cc, src/builtins/builtins-async-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_b5a29;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_TNode_JSFunction_3615};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_PromiseState_0_2, BitField_bool_28_1, BitField_bool_3_1};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor,
    Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_369c5, __Cr_source_location___impl_value_7fed1,
    __Cr_source_location___impl_value_b34f3, __Cr_source_location___impl_value_b60ea,
    __Cr_source_location___impl_value_dbfa5, __Cr_source_location___impl_value_e4ac7,
    __Cr_source_location___impl_value_e70c1,
};
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_JSFunction;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntegralT, PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_Object, TNode, Uint32T,
    Word32T, internal_MachineRepresentationOf_01265, internal_value_39b55, internal_value_ba666,
};
use crate::src::common::globals::{branch_hint, goto_hint, int31_t};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{AsyncResumeTask, ObjectTraits_AsyncResumeTask, ObjectTraits_Microtask};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

/// Describe fields of Context associated with the AsyncIterator unwrap closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueUnwrapContext {
    pub _empty: u8,
}

pub type ValueUnwrapContext_Fields = u32;
impl ValueUnwrapContext {
    pub const kDoneSlot: ValueUnwrapContext_Fields = Context::MIN_CONTEXT_SLOTS;
    pub const kLength: ValueUnwrapContext_Fields = Self::kDoneSlot + 1;
}

impl AsyncBuiltinsAssembler {
    /// Allocates an await context that stores the generator as extension.
    pub unsafe fn AllocateAwaitContext(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        generator: TNode<JSGeneratorObject>,
    ) -> TNode<Context> {
        let await_context = CodeAssembler::UncheckedCast::<HeapObject, Context>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::AllocateInNewSpace(
                &raw mut (*this).base.base,
                AsyncBuiltinsAssembler_AllocateAwaitContext_kAwaitContextSize,
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::AWAIT_CONTEXT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<Context>(await_context),
            map,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<Context>(await_context),
            offset_of!(Context, length_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base_CodeAssembler,
                Context::MIN_CONTEXT_EXTENDED_SLOTS,
            ),
        );
        let empty_scope_info = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::SCOPE_INFO_INDEX as i32,
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base,
            await_context,
            Context::SCOPE_INFO_INDEX as i32,
            empty_scope_info,
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base,
            await_context,
            Context::PREVIOUS_INDEX as i32,
            TNode::<Object>::new_T::<NativeContext>(native_context),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base,
            await_context,
            Context::EXTENSION_INDEX as i32,
            TNode::<Object>::new_T::<JSGeneratorObject>(generator),
        );
        await_context
    }
}

pub const AsyncBuiltinsAssembler_AllocateAwaitContext_kAwaitContextSize: i32 = 20;

impl AsyncBuiltinsAssembler {
    pub unsafe fn Await(
        this: *mut Self,
        context: TNode<Context>,
        mut generator: TNode<JSGeneratorObject>,
        value: TNode<JSAny>,
        outer_promise: TNode<JSPromise>,
        mut on_resolve_sfi: RootIndex,
        mut on_reject_sfi: RootIndex,
    ) -> TNode<Object> {
        let await_behavior: AsyncBuiltinsAssembler_AwaitBehavior = if on_resolve_sfi
            == root_index::kAsyncFunctionAwaitResolveClosureSharedFun
            || on_resolve_sfi == root_index::kAsyncGeneratorAwaitResolveClosureSharedFun
        {
            async_builtins_assembler_await_behavior::kResumeOnly
        } else {
            async_builtins_assembler_await_behavior::kNormal
        };
        {
            rt::temp!(t_1, __Cr_function_fn_b5a29);
            Self::Await_function_fn_ref(
                this,
                context,
                generator,
                value,
                outer_promise,
                {
                    __Cr_function_fn_b5a29::__Cr_ctor_Lambda_void_Lambda_647_96753(
                        t_1.p(),
                        AsyncBuiltinsAssembler_Await_Lambda {
                            this_: this,
                            generator: &raw mut generator,
                            on_resolve_sfi: &raw mut on_resolve_sfi,
                            on_reject_sfi: &raw mut on_reject_sfi,
                        },
                    );
                    t_1.live()
                },
                await_behavior,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncBuiltinsAssembler_Await_Lambda {
    pub this_: *mut AsyncBuiltinsAssembler,
    pub generator: *mut TNode<JSGeneratorObject>,
    pub on_resolve_sfi: *mut RootIndex,
    pub on_reject_sfi: *mut RootIndex,
}

impl AsyncBuiltinsAssembler_Await_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> pair_TNode_JSFunction_3615 {
        let await_context =
            AsyncBuiltinsAssembler::AllocateAwaitContext((*this).this_, native_context, *(*this).generator);
        let on_resolve = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            *(*this).on_resolve_sfi,
            await_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        );
        let on_reject = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            *(*this).on_reject_sfi,
            await_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        );
        __Cr_make_pair_T_T_525_9be21::<TNode<JSFunction>, TNode<JSFunction>>(on_resolve, on_reject)
    }
}

impl AsyncBuiltinsAssembler {
    /// Branches to |if_non_thenable| when |value| is guaranteed not to have a
    /// "then" property and no promise hooks/debug are active. Falls through to
    /// |if_slow| otherwise. Used to gate fast paths that skip promise/closure
    /// allocation for non-thenable awaited/yielded values.
    pub unsafe fn BranchIfNonThenable(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        if_non_thenable: *mut CodeAssemblerLabel,
        if_slow: *mut CodeAssemblerLabel,
    ) {
        // Fast-check that no promise hooks or debug machinery is active.
        let promiseHookFlags = CodeStubAssembler::PromiseHookFlags(&raw mut (*this).base.base);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(
                CodeStubAssembler::IsIsolatePromiseHookEnabledOrDebugIsActiveOrHasAsyncEventDelegate_TNode_Uint32T(
                    &raw mut (*this).base.base,
                    promiseHookFlags,
                ),
            ),
            if_slow,
            goto_hint::kNone,
        );
        // Non-JSReceiver values (Smis, strings, etc.) are guaranteed non-thenable
        // per ECMA-262 CreateResolvingFunctions step 2.d.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            if_non_thenable,
            goto_hint::kNone,
        );
        let value_heap_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            ));
        let value_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, value_heap_object);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiverMap(
                &raw mut (*this).base.base,
                value_map,
            )),
            if_non_thenable,
            goto_hint::kNone,
        );
        // JSReceiver: "then" is an interesting property, so the map's
        // may_have_interesting_properties bit tells us whether the object could
        // have a "then" own property. When the bit is not set, we know:
        // - No named interceptors (cuts off proxies, API objects)
        // - Not a dictionary-mode object
        // - No access checks needed
        // - No "then" in own descriptors
        // We still need to verify the prototype chain doesn't have "then".
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, value_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                { BitField_bool_28_1::base_kMask_687a3 },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::new_T::<Uint32T>(bit_field3),
            )),
            if_slow,
            goto_hint::kNone,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let object_prototype = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::INITIAL_OBJECT_PROTOTYPE_INDEX as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
                    CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, value_map),
                ),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(object_prototype),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e70c1.p() }),
            )),
            if_slow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPromiseThenProtectorCellInvalid(
                &raw mut (*this).base.base,
            )),
            if_slow,
            if_non_thenable,
            branch_hint::kNone,
        );
    }

    /// Allocates an AsyncResumeTask, stores all fields, and enqueues it on
    /// the microtask queue.  Used by both async generator yield and async
    /// function await fast paths.
    pub unsafe fn EnqueueAsyncResumeTask(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        generator: TNode<JSGeneratorObject>,
        value: TNode<Object>,
        kind: i32,
    ) {
        let task = CodeStubAssembler::Allocate(
            &raw mut (*this).base.base,
            size_of::<AsyncResumeTask>() as i32,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier(&raw mut (*this).base.base, task, root_index::kAsyncResumeTaskMap);
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_Microtask::kContinuationPreservedEmbedderDataOffset,
            CodeStubAssembler::GetContinuationPreservedEmbedderData(&raw mut (*this).base.base),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSGeneratorObject, { internal_value_39b55 }>(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_AsyncResumeTask::kGeneratorOffset,
            generator,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_AsyncResumeTask::kValueOffset,
            value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_AsyncResumeTask::kKindOffset,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, kind),
        );
        CodeAssembler::CallBuiltin::<HeapObject>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::EnqueueMicrotask,
            TNode::<Object>::new_T::<NativeContext>(native_context),
            task,
        );
    }

    /// Perform steps to resume generator after `value` is resolved.
    /// Returns the Promise-wrapped `value`.
    pub unsafe fn Await_function_fn_ref(
        this: *mut Self,
        context: TNode<Context>,
        generator: TNode<JSGeneratorObject>,
        mut value: TNode<JSAny>,
        outer_promise: TNode<JSPromise>,
        get_closures: *const __Cr_function_fn_b5a29,
        await_behavior: AsyncBuiltinsAssembler_AwaitBehavior,
    ) -> TNode<Object> {
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let promiseHookFlags = CodeStubAssembler::PromiseHookFlags(&raw mut (*this).base.base);
        let has_instrumentation =
            CodeStubAssembler::IsIsolatePromiseHookEnabledOrDebugIsActiveOrHasAsyncEventDelegate_TNode_Uint32T(
                &raw mut (*this).base.base,
                promiseHookFlags,
            );
        let mut bypass_closures = CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base.base_CodeAssembler);
        if await_behavior == async_builtins_assembler_await_behavior::kResumeOnly {
            bypass_closures = CodeAssembler::Word32BinaryNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<BoolT>(has_instrumentation),
            );
        }
        // Fast path for non-thenable values: skip creating a wrapper promise and
        // directly enqueue a microtask that will call the resolve handler.
        rt::local!(if_non_thenable_fast_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_non_thenable_fast_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_non_thenable_fast_path = rt::guard(if_non_thenable_fast_path);
        rt::local!(if_thenable_slow_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_thenable_slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_thenable_slow_path = rt::guard(if_thenable_slow_path);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        Self::BranchIfNonThenable(
            this,
            context,
            TNode::<Object>::new_T::<JSAny>(value),
            if_non_thenable_fast_path,
            if_thenable_slow_path,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_non_thenable_fast_path);
        {
            rt::local!(if_bypass_non_thenable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_bypass_non_thenable,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_bypass_non_thenable = rt::guard(if_bypass_non_thenable);
            rt::local!(if_normal_non_thenable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_normal_non_thenable,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_normal_non_thenable = rt::guard(if_normal_non_thenable);
            rt::local!(non_thenable_done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                non_thenable_done,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_thenable_done = rt::guard(non_thenable_done);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(bypass_closures),
                if_bypass_non_thenable,
                if_normal_non_thenable,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_bypass_non_thenable);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<
                JSAny,
                JSGeneratorObject,
                ReadOnly<Undefined>,
                Object,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::AsyncAwaitNonThenableFastPath,
                TNode::<Object>::new_T::<NativeContext>(native_context),
                value,
                generator,
                CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, non_thenable_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_normal_non_thenable);
            let closures = __Cr_function_fn_b5a29::__Cr_call_T_const_bc355(get_closures, native_context);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSAny, JSFunction, ReadOnly<Undefined>, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::AsyncAwaitNonThenableFastPath,
                TNode::<Object>::new_T::<NativeContext>(native_context),
                value,
                closures.first,
                CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, non_thenable_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, non_thenable_done);
            // Return undefined - the caller will handle the actual return value.
            // This matches what PerformPromiseThen returns for the throwaway promise.
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_result,
                TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_thenable_slow_path);
        // We do the `PromiseResolve(%Promise%,value)` avoiding to unnecessarily
        // create wrapper promises. Now if {value} is already a promise with the
        // intrinsics %Promise% constructor as its "constructor", we don't need
        // to allocate the wrapper promise.
        {
            rt::local!(var_value, TypedCodeAssemblerVariable<JSAny>);
            TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
                var_value,
                value,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_value = rt::guard(var_value);
            rt::local!(if_slow_path, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_slow_path,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_slow_path = rt::guard(if_slow_path);
            rt::local!(if_done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_done,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_done = rt::guard(if_done);
            rt::local!(if_slow_constructor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_slow_constructor,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_slow_constructor = rt::guard(if_slow_constructor);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<JSAny>(value),
                )),
                if_slow_path,
                goto_hint::kNone,
            );
            let value_object =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                ));
            let value_map = CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSAnyNotSmi>(value_object),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSPromiseMap(
                    &raw mut (*this).base.base,
                    value_map,
                )),
                if_slow_path,
                goto_hint::kNone,
            );
            // We can skip the "constructor" lookup on {value} if it's [[Prototype]]
            // is the (initial) Promise.prototype and the @@species protector is
            // intact, as that guards the lookup path for "constructor" on
            // JSPromise instances which have the (initial) Promise.prototype.
            let promise_prototype = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::PROMISE_PROTOTYPE_INDEX as i32,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode::<Union_Smi_Object_aab6>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
                        CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, value_map),
                    ),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(promise_prototype),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b60ea.p() }),
                )),
                if_slow_constructor,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPromiseSpeciesProtectorCellInvalid(
                    &raw mut (*this).base.base,
                )),
                if_slow_constructor,
                if_done,
                branch_hint::kNone,
            );
            // At this point, {value} doesn't have the initial promise prototype or
            // the promise @@species protector was invalidated, but {value} could still
            // have the %Promise% as its "constructor", so we need to check that as
            // well.
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_slow_constructor);
            let value_constructor = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base,
                context,
                value,
                Handle::<Name>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_constructor_string_80644(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base.base_CodeAssembler,
                    ))
                        as *mut FactoryBase<Factory>),
                ),
            ));
            let promise_function = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::PROMISE_FUNCTION_INDEX as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value_constructor),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(promise_function),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b34f3.p() }),
                )),
                if_done,
                if_slow_path,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_slow_path);
            // We need to mark the {value} wrapper as having {outer_promise}
            // as its parent, which is why we need to inline a good chunk of
            // logic from the `PromiseResolve` builtin here.
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                var_value,
                TNode::<JSAny>::new_T::<JSPromise>(TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    TNode::<Object>::new_T::<JSPromise>(outer_promise),
                )),
            );
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAny, JSAny, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ResolvePromise,
                TNode::<Object>::new_T::<NativeContext>(native_context),
                TypedCodeAssemblerVariable::<JSAny>::value(var_value),
                value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_done);
            value = TypedCodeAssemblerVariable::<JSAny>::value(var_value);
        }
        // Get or allocate resolve and reject handlers conditionally.
        rt::local!(var_on_resolve, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_on_resolve,
            TNode::<Object>::new_T::<JSGeneratorObject>(generator),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_on_resolve = rt::guard(var_on_resolve);
        rt::local!(var_on_reject, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_on_reject,
            TNode::<Object>::new_T::<JSGeneratorObject>(generator),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_on_reject = rt::guard(var_on_reject);
        rt::local!(if_load_closures, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_load_closures,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_load_closures = rt::guard(if_load_closures);
        rt::local!(if_load_closures_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_load_closures_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_load_closures_done = rt::guard(if_load_closures_done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(bypass_closures),
            if_load_closures_done,
            if_load_closures,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_load_closures);
        let closures = __Cr_function_fn_b5a29::__Cr_call_T_const_bc355(get_closures, native_context);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_on_resolve,
            TNode::<Object>::new_T::<JSFunction>(closures.first),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_on_reject,
            TNode::<Object>::new_T::<JSFunction>(closures.second),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_load_closures_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_load_closures_done);
        // Deal with PromiseHooks and debug support in the runtime. This
        // also allocates the throwaway promise, which is only needed in
        // case of PromiseHooks or debugging.
        rt::local!(var_throwaway, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_throwaway,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_throwaway = rt::guard(var_throwaway);
        rt::local!(if_instrumentation, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_instrumentation,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_instrumentation = rt::guard(if_instrumentation);
        rt::local!(if_instrumentation_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_instrumentation_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_instrumentation_done = rt::guard(if_instrumentation_done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_instrumentation),
            if_instrumentation,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_instrumentation_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_instrumentation);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_throwaway,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_T_1410::<
                JSAny,
                JSPromise,
                JSGeneratorObject,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDebugAsyncFunctionSuspended,
                TNode::<Object>::new_T::<NativeContext>(native_context),
                value,
                outer_promise,
                TypedCodeAssemblerVariable::<Object>::value(var_on_reject),
                generator,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_instrumentation_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_instrumentation_done);
        // Fast-path: if outer promise hooks are disabled, and value is a fulfilled
        // JSPromise, we can skip PerformPromiseThen and directly enqueue a Fulfill
        // reaction job.
        rt::local!(if_perform_promise_then, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_perform_promise_then,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_perform_promise_then = rt::guard(if_perform_promise_then);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<Object>::value(var_throwaway),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dbfa5.p() }),
            )),
            if_perform_promise_then,
            goto_hint::kNone,
        );
        let js_promise =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSPromise(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            ));
        let promise_flags = CodeStubAssembler::SmiToInt32(
            &raw mut (*this).base.base,
            CodeStubAssembler::LoadObjectField_Smi(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSPromise>(js_promise),
                offset_of!(JSPromise, flags_) as i32,
            ),
        );
        let status = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            promise_flags,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                BitField_PromiseState_0_2::base_kMask_0f890 as i32,
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(status),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Promise::kFulfilled as i32,
                )),
            )),
            if_perform_promise_then,
            goto_hint::kNone,
        );
        // Mark the promise as handled.
        let new_flags = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            promise_flags,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                BitField_bool_3_1::base_kMask_5ca20 as i32,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSPromise>(js_promise),
            offset_of!(JSPromise, flags_) as i32,
            CodeStubAssembler::SmiFromInt32(&raw mut (*this).base.base, new_flags),
        );
        // Extract the fulfilled value.
        let fulfilled_value = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSPromise>(js_promise),
            offset_of!(JSPromise, reactions_or_result_) as i32,
        );
        // Enqueue the reaction job natively.
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Object, ReadOnly<Undefined>, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::AsyncAwaitNonThenableFastPath,
            TNode::<Object>::new_T::<NativeContext>(native_context),
            fulfilled_value,
            TypedCodeAssemblerVariable::<Object>::value(var_on_resolve),
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_perform_promise_then);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<JSAny, Object, Object, Object, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::PerformPromiseThen,
                TNode::<Object>::new_T::<NativeContext>(native_context),
                value,
                TypedCodeAssemblerVariable::<Object>::value(var_on_resolve),
                TypedCodeAssemblerVariable::<Object>::value(var_on_reject),
                TypedCodeAssemblerVariable::<Object>::value(var_throwaway),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    /// Optimized Await for async functions that lazily allocates closures on
    /// first await and reuses them for subsequent awaits. This avoids per-await
    /// allocation of the context and closures, and saves memory for async
    /// functions that never suspend.
    pub unsafe fn AwaitWithReusableClosures(
        this: *mut Self,
        context: TNode<Context>,
        mut async_function_object: TNode<JSAsyncFunctionObject>,
        value: TNode<JSAny>,
        outer_promise: TNode<JSPromise>,
    ) -> TNode<Object> {
        rt::temp!(t_1, __Cr_function_fn_b5a29);
        Self::Await_function_fn_ref(
            this,
            context,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            value,
            outer_promise,
            {
                __Cr_function_fn_b5a29::__Cr_ctor_Lambda_void_Lambda_647_f24c1(
                    t_1.p(),
                    AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda {
                        this_: this,
                        async_function_object: &raw mut async_function_object,
                    },
                );
                t_1.live()
            },
            async_builtins_assembler_await_behavior::kNormal,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda {
    /// Lazily allocate closures on first await, then reuse them for
    /// subsequent awaits.
    pub this_: *mut AsyncBuiltinsAssembler,
    pub async_function_object: *mut TNode<JSAsyncFunctionObject>,
}

impl AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> pair_TNode_JSFunction_3615 {
        // Lazily allocate closures on first await, then reuse them for
        // subsequent awaits.
        rt::local!(var_on_resolve, TypedCodeAssemblerVariable<JSFunction>);
        TypedCodeAssemblerVariable::<JSFunction>::ctor::<{ PhiMachineRepresentationOf_JSFunction }>(
            var_on_resolve,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
        );
        let _var_on_resolve = rt::guard(var_on_resolve);
        rt::local!(var_on_reject, TypedCodeAssemblerVariable<JSFunction>);
        TypedCodeAssemblerVariable::<JSFunction>::ctor::<{ PhiMachineRepresentationOf_JSFunction }>(
            var_on_reject,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
        );
        let _var_on_reject = rt::guard(var_on_reject);
        rt::local!(closures_ready, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            closures_ready,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _closures_ready = rt::guard(closures_ready);
        rt::local!(allocate_closures, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            allocate_closures,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _allocate_closures = rt::guard(allocate_closures);
        let maybe_resolve = CodeStubAssembler::LoadObjectField_HeapObject(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*(*this).this_).base.base,
                TNode::<Object>::new_T::<HeapObject>(maybe_resolve),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4ac7.p() }),
            )),
            allocate_closures,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(
            var_on_resolve,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSFunction(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    maybe_resolve,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(
            var_on_reject,
            CodeStubAssembler::LoadObjectField_JSFunction(
                &raw mut (*(*this).this_).base.base,
                TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(*(*this).async_function_object),
                offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, closures_ready);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, allocate_closures);
        let await_context = AsyncBuiltinsAssembler::AllocateAwaitContext(
            (*this).this_,
            native_context,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncFunctionObject>(*(*this).async_function_object),
        );
        let resolve_closure = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            root_index::kAsyncFunctionAwaitResolveClosureSharedFun,
            await_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        );
        let reject_closure = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            root_index::kAsyncFunctionAwaitRejectClosureSharedFun,
            await_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
            TNode::<Object>::new_T::<JSFunction>(resolve_closure),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            TNode::<Object>::new_T::<JSFunction>(reject_closure),
        );
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(var_on_resolve, resolve_closure);
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(var_on_reject, reject_closure);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, closures_ready);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, closures_ready);
        __Cr_make_pair_T_T_525_9be21::<TNode<JSFunction>, TNode<JSFunction>>(
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_resolve),
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_reject),
        )
    }
}

impl AsyncBuiltinsAssembler {
    /// Return a new built-in function object as defined in
    /// Async Iterator Value Unwrap Functions
    pub unsafe fn CreateUnwrapClosure(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        done: TNode<Boolean>,
    ) -> TNode<JSFunction> {
        let closure_context = Self::AllocateAsyncIteratorValueUnwrapContext(this, native_context, done);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*this).base.base,
            root_index::kAsyncIteratorValueUnwrapSharedFun,
            closure_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        )
    }

    pub unsafe fn AllocateAsyncIteratorValueUnwrapContext(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        done: TNode<Boolean>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            native_context,
            int31_t::new(ValueUnwrapContext::kLength as i32),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base,
            context,
            ValueUnwrapContext::kDoneSlot as i32,
            TNode::<Object>::new_T::<Boolean>(done),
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

impl rt::Destroy for AsyncIteratorValueUnwrapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncIteratorValueUnwrapAssembler) { AsyncIteratorValueUnwrapAssembler::dtor(this) }
}

impl AsyncIteratorValueUnwrapAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::ctor(this as *mut AsyncBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
    }

    pub unsafe fn GenerateAsyncIteratorValueUnwrapImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_369c5.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fed1.p() }),
        );
        let done = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            ValueUnwrapContext::kDoneSlot as i32,
        );
        let unwrapped_value = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Object, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::CreateIterResultObject,
            TNode::<Object>::new_T::<Context>(context),
            value,
            done,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base.base_CodeAssembler, unwrapped_value);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncBuiltinsAssembler::dtor(this as *mut AsyncBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn AsyncIteratorValueUnwrap(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-async-iterator-value-unwrap-functions
        rt::local!(assembler, AsyncIteratorValueUnwrapAssembler);
        AsyncIteratorValueUnwrapAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncIteratorValueUnwrap".as_ptr(),
            c"../../src/builtins/builtins-async-gen.cc".as_ptr(),
            402,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::AsyncIteratorValueUnwrap);
        AsyncIteratorValueUnwrapAssembler::GenerateAsyncIteratorValueUnwrapImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncBuiltinsAssembler {
    pub base: PromiseBuiltinsAssembler,
}

impl AsyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PromiseBuiltinsAssembler::dtor(this as *mut PromiseBuiltinsAssembler); }
}

pub type AsyncBuiltinsAssembler_AwaitBehavior = bool;
pub mod async_builtins_assembler_await_behavior {
    pub const kNormal: bool = false;
    pub const kResumeOnly: bool = true;
}

impl AsyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        PromiseBuiltinsAssembler::ctor(this as *mut PromiseBuiltinsAssembler, state);
    }
}
