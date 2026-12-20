// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-gen.cc, src/builtins/builtins-async-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_PromiseState_0_2, BitField_bool_3_1};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor,
    Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::builtins_promise_gen::PromiseBuiltinsAssembler;
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_b5a29;
use crate::src::builtins::copies::lib::__optional::optional::optional_TNode_NativeContext;
use crate::src::builtins::copies::lib::__utility::pair::{
    make_pair_443d, make_pair_TNode_JSFunction_557e, pair_TNode_JSFunction_3615,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_369c5, __Cr_source_location___impl_value_7fed1,
    __Cr_source_location___impl_value_b34f3, __Cr_source_location___impl_value_b60ea,
    __Cr_source_location___impl_value_dbfa5, __Cr_source_location___impl_value_e4ac7,
    __Cr_source_location___impl_value_e70c1,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_JSAsyncFunctionObject, TNode_JSGeneratorObject, TNode_NativeContext,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_Object_1,
    TypedCodeAssemblerVariable_JSAny, TypedCodeAssemblerVariable_JSFunction,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Boolean, TNode_Context, TNode_HeapObject, TNode_IntegralT, TNode_JSAny, TNode_JSFunction,
    TNode_JSPromise, TNode_MaybeObject, TNode_Object, TNode_Word32T,
};
use crate::src::common::globals::{branch_hint, goto_hint, int31_t};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, TypedCodeAssemblerVariable_Object,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_Name;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_generator::JSAsyncFunctionObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{AsyncResumeTask, ObjectTraits_AsyncResumeTask, ObjectTraits_Microtask};
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

// Describe fields of Context associated with the AsyncIterator unwrap closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueUnwrapContext {
    pub _empty: u8,
}

pub type ValueUnwrapContext_Fields = u32;
impl ValueUnwrapContext {
    pub const kDoneSlot: ValueUnwrapContext_Fields = Context::MIN_CONTEXT_SLOTS;
    pub const kLength: ValueUnwrapContext_Fields = 3;
}

impl AsyncBuiltinsAssembler {
    pub unsafe fn AllocateAwaitContext(
        this: *mut Self,
        native_context: TNode_NativeContext,
        generator: TNode_JSGeneratorObject,
    ) -> TNode_Context {
        let await_context = CodeAssembler::UncheckedCast_Context_HeapObject(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::AllocateInNewSpace(
                &raw mut (*this).base.base,
                AsyncBuiltinsAssembler_AllocateAwaitContext_kAwaitContextSize,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::AWAIT_CONTEXT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_Context(await_context),
            map,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_Context(await_context),
            offset_of!(Context, length_) as i32,
            CodeAssembler::SmiConstant_Field(
                &raw mut (*this).base.base.base_CodeAssembler,
                Context::MIN_CONTEXT_EXTENDED_SLOTS,
            ),
        );
        let empty_scope_info = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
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
            TNode_Object::new_NativeContext(native_context),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base,
            await_context,
            Context::EXTENSION_INDEX as i32,
            TNode_Object::new_JSGeneratorObject(generator),
        );
        await_context
    }
}

pub const AsyncBuiltinsAssembler_AllocateAwaitContext_kAwaitContextSize: i32 = 20;

impl AsyncBuiltinsAssembler {
    pub unsafe fn Await(
        this: *mut Self,
        context: TNode_Context,
        mut generator: TNode_JSGeneratorObject,
        value: TNode_JSAny,
        outer_promise: TNode_JSPromise,
        mut on_resolve_sfi: RootIndex,
        mut on_reject_sfi: RootIndex,
    ) -> TNode_Object {
        let await_behavior: AsyncBuiltinsAssembler_AwaitBehavior = if on_resolve_sfi
            == root_index::kAsyncFunctionAwaitResolveClosureSharedFun
            || on_resolve_sfi == root_index::kAsyncGeneratorAwaitResolveClosureSharedFun
        {
            async_builtins_assembler_await_behavior::kResumeOnly
        } else {
            async_builtins_assembler_await_behavior::kNormal
        };
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5a29);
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
    pub generator: *mut TNode_JSGeneratorObject,
    pub on_resolve_sfi: *mut RootIndex,
    pub on_reject_sfi: *mut RootIndex,
}

impl AsyncBuiltinsAssembler_Await_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode_NativeContext) -> pair_TNode_JSFunction_3615 {
        let await_context =
            AsyncBuiltinsAssembler::AllocateAwaitContext((*this).this_, native_context, *(*this).generator);
        let on_resolve = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            *(*this).on_resolve_sfi,
            await_context,
            optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
                native_context,
            ),
        );
        let on_reject = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            *(*this).on_reject_sfi,
            await_context,
            optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
                native_context,
            ),
        );
        make_pair_443d(on_resolve, on_reject)
    }
}

impl AsyncBuiltinsAssembler {
    pub unsafe fn BranchIfNonThenable(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        if_non_thenable: *mut CodeAssemblerLabel,
        if_slow: *mut CodeAssemblerLabel,
    ) {
        // Fast-check that no promise hooks or debug machinery is active.
        let promiseHookFlags = CodeStubAssembler::PromiseHookFlags(&raw mut (*this).base.base);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(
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
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(value),
            )),
            if_non_thenable,
            goto_hint::kNone,
        );
        let value_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base.base_CodeAssembler, value, rt::EMPTY.as_ptr()),
        );
        let value_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, value_heap_object);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiverMap(&raw mut (*this).base.base, value_map)),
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
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_28_1(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(bit_field3),
            )),
            if_slow,
            goto_hint::kNone,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let object_prototype = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::INITIAL_OBJECT_PROTOTYPE_INDEX as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, value_map)),
                TNode_0ae0::new_Object(object_prototype),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e70c1.p() }),
            )),
            if_slow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPromiseThenProtectorCellInvalid(
                &raw mut (*this).base.base,
            )),
            if_slow,
            if_non_thenable,
            branch_hint::kNone,
        );
    }

    pub unsafe fn EnqueueAsyncResumeTask(
        this: *mut Self,
        native_context: TNode_NativeContext,
        generator: TNode_JSGeneratorObject,
        value: TNode_Object,
        kind: i32,
    ) {
        let task = CodeStubAssembler::Allocate(
            &raw mut (*this).base.base,
            size_of::<AsyncResumeTask>() as i32,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier(&raw mut (*this).base.base, task, root_index::kAsyncResumeTaskMap);
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_Microtask::kContinuationPreservedEmbedderDataOffset,
            CodeStubAssembler::GetContinuationPreservedEmbedderData(&raw mut (*this).base.base),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_JSGeneratorObject(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_AsyncResumeTask::kGeneratorOffset,
            generator,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_AsyncResumeTask::kValueOffset,
            value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            task,
            ObjectTraits_AsyncResumeTask::kKindOffset,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, kind),
        );
        CodeAssembler::CallBuiltin_Object_TNode_HeapObject(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::EnqueueMicrotask,
            TNode_Object::new_NativeContext(native_context),
            task,
        );
    }

    pub unsafe fn Await_function_fn_ref(
        this: *mut Self,
        context: TNode_Context,
        generator: TNode_JSGeneratorObject,
        mut value: TNode_JSAny,
        outer_promise: TNode_JSPromise,
        get_closures: *const __Cr_function_fn_b5a29,
        await_behavior: AsyncBuiltinsAssembler_AwaitBehavior,
    ) -> TNode_Object {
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
                TNode_Word32T::new_BoolT(has_instrumentation),
            );
        }
        // Fast path for non-thenable values: skip creating a wrapper promise and
        // directly enqueue a microtask that will call the resolve handler.
        let mut if_non_thenable_fast_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_non_thenable_fast_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_non_thenable_fast_path = rt::guard(&raw mut if_non_thenable_fast_path);
        let mut if_thenable_slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_thenable_slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_thenable_slow_path = rt::guard(&raw mut if_thenable_slow_path);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        Self::BranchIfNonThenable(
            this,
            context,
            TNode_Object::new_JSAny(value),
            &raw mut if_non_thenable_fast_path,
            &raw mut if_thenable_slow_path,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_non_thenable_fast_path);
        {
            let mut if_bypass_non_thenable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_bypass_non_thenable,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_bypass_non_thenable = rt::guard(&raw mut if_bypass_non_thenable);
            let mut if_normal_non_thenable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_normal_non_thenable,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_normal_non_thenable = rt::guard(&raw mut if_normal_non_thenable);
            let mut non_thenable_done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut non_thenable_done,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_thenable_done = rt::guard(&raw mut non_thenable_done);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(bypass_closures),
                &raw mut if_bypass_non_thenable,
                &raw mut if_normal_non_thenable,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_bypass_non_thenable);
            CodeAssembler::CallBuiltin_Object_d817(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::AsyncAwaitNonThenableFastPath,
                TNode_Object::new_NativeContext(native_context),
                value,
                generator,
                CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut non_thenable_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_normal_non_thenable);
            let closures = __Cr_function_fn_b5a29::call(get_closures, native_context);
            CodeAssembler::CallBuiltin_Object_384a(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::AsyncAwaitNonThenableFastPath,
                TNode_Object::new_NativeContext(native_context),
                value,
                closures.first,
                CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut non_thenable_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut non_thenable_done);
            // Return undefined - the caller will handle the actual return value.
            // This matches what PerformPromiseThen returns for the throwaway promise.
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_result,
                TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_thenable_slow_path);
        // We do the `PromiseResolve(%Promise%,value)` avoiding to unnecessarily
        // create wrapper promises. Now if {value} is already a promise with the
        // intrinsics %Promise% constructor as its "constructor", we don't need
        // to allocate the wrapper promise.
        {
            let mut var_value = rt::room!(TypedCodeAssemblerVariable_JSAny);
            TypedCodeAssemblerVariable_JSAny::ctor_TNode_JSAny(
                &raw mut var_value,
                value,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_value = rt::guard(&raw mut var_value);
            let mut if_slow_path = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_slow_path,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_slow_path = rt::guard(&raw mut if_slow_path);
            let mut if_done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_done,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_done = rt::guard(&raw mut if_done);
            let mut if_slow_constructor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_slow_constructor,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_slow_constructor = rt::guard(&raw mut if_slow_constructor);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_JSAny(value),
                )),
                &raw mut if_slow_path,
                goto_hint::kNone,
            );
            let value_object =
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                ));
            let value_map =
                CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSAnyNotSmi(value_object));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSPromiseMap(&raw mut (*this).base.base, value_map)),
                &raw mut if_slow_path,
                goto_hint::kNone,
            );
            // We can skip the "constructor" lookup on {value} if it's [[Prototype]]
            // is the (initial) Promise.prototype and the @@species protector is
            // intact, as that guards the lookup path for "constructor" on
            // JSPromise instances which have the (initial) Promise.prototype.
            let promise_prototype = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::PROMISE_PROTOTYPE_INDEX as i32,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                        &raw mut (*this).base.base,
                        value_map,
                    )),
                    TNode_0ae0::new_Object(promise_prototype),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b60ea.p() }),
                )),
                &raw mut if_slow_constructor,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPromiseSpeciesProtectorCellInvalid(
                    &raw mut (*this).base.base,
                )),
                &raw mut if_slow_constructor,
                &raw mut if_done,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_slow_constructor);
            let value_constructor = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base,
                context,
                value,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(Isolate::factory(
                    CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler),
                )
                    as *mut FactoryBase_Factory)),
            ));
            let promise_function = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::PROMISE_FUNCTION_INDEX as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_Object(value_constructor),
                    TNode_0ae0::new_Object(promise_function),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b34f3.p() }),
                )),
                &raw mut if_done,
                &raw mut if_slow_path,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_slow_path);
            // We need to mark the {value} wrapper as having {outer_promise}
            // as its parent, which is why we need to inline a good chunk of
            // logic from the `PromiseResolve` builtin here.
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut var_value,
                TNode_JSAny::new_JSPromise(TorqueGeneratedExportedMacrosAssembler::NewJSPromise_TNode_Object(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    TNode_Object::new_JSPromise(outer_promise),
                )),
            );
            CodeAssembler::CallBuiltin_Object_TNode_JSAny_TNode_JSAny(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ResolvePromise,
                TNode_Object::new_NativeContext(native_context),
                TypedCodeAssemblerVariable_JSAny::value(&raw const var_value),
                value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_done);
            value = TypedCodeAssemblerVariable_JSAny::value(&raw const var_value);
        }
        let mut var_on_resolve = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_on_resolve,
            TNode_Object::new_JSGeneratorObject(generator),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_on_resolve = rt::guard(&raw mut var_on_resolve);
        let mut var_on_reject = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_on_reject,
            TNode_Object::new_JSGeneratorObject(generator),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_on_reject = rt::guard(&raw mut var_on_reject);
        let mut if_load_closures = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_load_closures,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_load_closures = rt::guard(&raw mut if_load_closures);
        let mut if_load_closures_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_load_closures_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_load_closures_done = rt::guard(&raw mut if_load_closures_done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(bypass_closures),
            &raw mut if_load_closures_done,
            &raw mut if_load_closures,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_load_closures);
        let closures = __Cr_function_fn_b5a29::call(get_closures, native_context);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_on_resolve,
            TNode_Object::new_JSFunction(closures.first),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_on_reject,
            TNode_Object::new_JSFunction(closures.second),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_load_closures_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_load_closures_done);
        let mut var_throwaway = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_throwaway,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_throwaway = rt::guard(&raw mut var_throwaway);
        let mut if_instrumentation = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_instrumentation,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_instrumentation = rt::guard(&raw mut if_instrumentation);
        let mut if_instrumentation_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_instrumentation_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_instrumentation_done = rt::guard(&raw mut if_instrumentation_done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_instrumentation),
            &raw mut if_instrumentation,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_instrumentation_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_instrumentation);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_throwaway,
            CodeAssembler::CallRuntime_Object_bed6(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDebugAsyncFunctionSuspended,
                TNode_Object::new_NativeContext(native_context),
                value,
                outer_promise,
                TypedCodeAssemblerVariable_Object::value(&raw const var_on_reject),
                generator,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_instrumentation_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_instrumentation_done);
        // Fast-path: if outer promise hooks are disabled, and value is a fulfilled
        // JSPromise, we can skip PerformPromiseThen and directly enqueue a Fulfill
        // reaction job.
        let mut if_perform_promise_then = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_perform_promise_then,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_perform_promise_then = rt::guard(&raw mut if_perform_promise_then);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable_Object::value(&raw const var_throwaway),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dbfa5.p() }),
            )),
            &raw mut if_perform_promise_then,
            goto_hint::kNone,
        );
        let js_promise = CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSPromise_JSPromise(
            &mut CodeAssembler::Cast_JSAny(&raw mut (*this).base.base.base_CodeAssembler, value, rt::EMPTY.as_ptr()),
        );
        let promise_flags = CodeStubAssembler::SmiToInt32(
            &raw mut (*this).base.base,
            CodeStubAssembler::LoadObjectField_Smi(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSPromise(js_promise),
                offset_of!(JSPromise, flags_) as i32,
            ),
        );
        let status = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            promise_flags,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                BitField_PromiseState_0_2::kMask as i32,
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(status),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Promise::kFulfilled as i32,
                )),
            )),
            &raw mut if_perform_promise_then,
            goto_hint::kNone,
        );
        // Mark the promise as handled.
        let new_flags = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            promise_flags,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                BitField_bool_3_1::kMask as i32,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSPromise(js_promise),
            offset_of!(JSPromise, flags_) as i32,
            CodeStubAssembler::SmiFromInt32(&raw mut (*this).base.base, new_flags),
        );
        // Extract the fulfilled value.
        let fulfilled_value = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSPromise(js_promise),
            offset_of!(JSPromise, reactions_or_result_) as i32,
        );
        // Enqueue the reaction job natively.
        CodeAssembler::CallBuiltin_Object_7422(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::AsyncAwaitNonThenableFastPath,
            TNode_Object::new_NativeContext(native_context),
            fulfilled_value,
            TypedCodeAssemblerVariable_Object::value(&raw const var_on_resolve),
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_perform_promise_then);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_11ee(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::PerformPromiseThen,
                TNode_Object::new_NativeContext(native_context),
                value,
                TypedCodeAssemblerVariable_Object::value(&raw const var_on_resolve),
                TypedCodeAssemblerVariable_Object::value(&raw const var_on_reject),
                TypedCodeAssemblerVariable_Object::value(&raw const var_throwaway),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        TypedCodeAssemblerVariable_Object::value(&raw const var_result)
    }

    pub unsafe fn AwaitWithReusableClosures(
        this: *mut Self,
        context: TNode_Context,
        mut async_function_object: TNode_JSAsyncFunctionObject,
        value: TNode_JSAny,
        outer_promise: TNode_JSPromise,
    ) -> TNode_Object {
        rt::large_temp!(t_1, __Cr_function_fn_b5a29);
        Self::Await_function_fn_ref(
            this,
            context,
            TNode_JSGeneratorObject::new_JSAsyncFunctionObject(async_function_object),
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
    pub this_: *mut AsyncBuiltinsAssembler,
    pub async_function_object: *mut TNode_JSAsyncFunctionObject,
}

impl AsyncBuiltinsAssembler_AwaitWithReusableClosures_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode_NativeContext) -> pair_TNode_JSFunction_3615 {
        let mut var_on_resolve = rt::room!(TypedCodeAssemblerVariable_JSFunction);
        TypedCodeAssemblerVariable_JSFunction::ctor(
            &raw mut var_on_resolve,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
        );
        let _var_on_resolve = rt::guard(&raw mut var_on_resolve);
        let mut var_on_reject = rt::room!(TypedCodeAssemblerVariable_JSFunction);
        TypedCodeAssemblerVariable_JSFunction::ctor(
            &raw mut var_on_reject,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
        );
        let _var_on_reject = rt::guard(&raw mut var_on_reject);
        let mut closures_ready = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut closures_ready,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _closures_ready = rt::guard(&raw mut closures_ready);
        let mut allocate_closures = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut allocate_closures,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _allocate_closures = rt::guard(&raw mut allocate_closures);
        let maybe_resolve = CodeStubAssembler::LoadObjectField_HeapObject(
            &raw mut (*(*this).this_).base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*(*this).this_).base.base,
                TNode_Object::new_HeapObject(maybe_resolve),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4ac7.p() }),
            )),
            &raw mut allocate_closures,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_JSFunction::op_assign(
            &raw mut var_on_resolve,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSFunction_JSFunction(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    maybe_resolve,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        TypedCodeAssemblerVariable_JSFunction::op_assign(
            &raw mut var_on_reject,
            CodeStubAssembler::LoadObjectField_JSFunction(
                &raw mut (*(*this).this_).base.base,
                TNode_HeapObject::new_JSAsyncFunctionObject(*(*this).async_function_object),
                offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, &raw mut closures_ready);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, &raw mut allocate_closures);
        let await_context = AsyncBuiltinsAssembler::AllocateAwaitContext(
            (*this).this_,
            native_context,
            TNode_JSGeneratorObject::new_JSAsyncFunctionObject(*(*this).async_function_object),
        );
        let resolve_closure = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            root_index::kAsyncFunctionAwaitResolveClosureSharedFun,
            await_context,
            optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
                native_context,
            ),
        );
        let reject_closure = CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*(*this).this_).base.base,
            root_index::kAsyncFunctionAwaitRejectClosureSharedFun,
            await_context,
            optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
                native_context,
            ),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
            TNode_Object::new_JSFunction(resolve_closure),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(*(*this).async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            TNode_Object::new_JSFunction(reject_closure),
        );
        TypedCodeAssemblerVariable_JSFunction::op_assign(&raw mut var_on_resolve, resolve_closure);
        TypedCodeAssemblerVariable_JSFunction::op_assign(&raw mut var_on_reject, reject_closure);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, &raw mut closures_ready);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, &raw mut closures_ready);
        make_pair_TNode_JSFunction_557e(
            TypedCodeAssemblerVariable_JSFunction::value(&raw const var_on_resolve),
            TypedCodeAssemblerVariable_JSFunction::value(&raw const var_on_reject),
        )
    }
}

impl AsyncBuiltinsAssembler {
    pub unsafe fn CreateUnwrapClosure(
        this: *mut Self,
        native_context: TNode_NativeContext,
        done: TNode_Boolean,
    ) -> TNode_JSFunction {
        let closure_context = Self::AllocateAsyncIteratorValueUnwrapContext(this, native_context, done);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*this).base.base,
            root_index::kAsyncIteratorValueUnwrapSharedFun,
            closure_context,
            optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
                native_context,
            ),
        )
    }

    pub unsafe fn AllocateAsyncIteratorValueUnwrapContext(
        this: *mut Self,
        native_context: TNode_NativeContext,
        done: TNode_Boolean,
    ) -> TNode_Context {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            native_context,
            int31_t::new(ValueUnwrapContext::kLength as i32),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base,
            context,
            ValueUnwrapContext::kDoneSlot as i32,
            TNode_Object::new_Boolean(done),
        );
        context
    }
}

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
        let unwrapped_value = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::CreateIterResultObject,
            TNode_Object::new_Context(context),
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncBuiltinsAssembler::dtor(this as *mut AsyncBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn AsyncIteratorValueUnwrap(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncIteratorValueUnwrapAssembler);
        AsyncIteratorValueUnwrapAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncIteratorValueUnwrap".as_ptr(),
            c"../../src/builtins/builtins-async-gen.cc".as_ptr(),
            402,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base, builtin::AsyncIteratorValueUnwrap);
        AsyncIteratorValueUnwrapAssembler::GenerateAsyncIteratorValueUnwrapImpl(&raw mut assembler);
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
