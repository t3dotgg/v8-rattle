// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-disposable-stack.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, HandleScope, direct_handle_Object, internal_direct_handle_T_Isolate_ptr_140_2837b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{HeapObject, IsJSAsyncDisposableStack, IsJSReceiver_Tagged_HeapObject};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::js_disposable_stack::{
    JSAsyncDisposableStack, JSDisposableStackBase, disposable_stack_state, dispose_method_call_type,
    dispose_method_hint, js_disposable_stack_base_async_disposable_stack_context_slots,
    js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsNullOrUndefined;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    ReadOnly, Tagged_HeapObject, Tagged_Object, Tagged_Union_Object_Hole, internal_Tagged_c3d49,
};
use crate::src::objects::union::{JSAny, JSCallable};
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackOnFulfilled(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackOnFulfilled(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackOnFulfilled(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle::<JSDisposableStackBase>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSDisposableStackBase>(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kStack,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let promise = DirectHandle::<JSPromise>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSPromise>(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kOuterPromise,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if JSAsyncDisposableStack::NextDisposeAsyncIteration(isolate, stack, promise).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackOnRejected(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackOnRejected(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackOnRejected(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle::<JSDisposableStackBase>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSDisposableStackBase>(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kStack,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let promise = DirectHandle::<JSPromise>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSPromise>(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kOuterPromise,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let rejection_error = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // (TODO:rezvan): Pass the correct pending message.
    let message = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::pending_message(isolate), isolate);
    JSDisposableStackBase::HandleErrorInDisposal(isolate, stack, rejection_error, message);
    if JSAsyncDisposableStack::NextDisposeAsyncIteration(isolate, stack, promise).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    /// Part of
    /// https://tc39.es/proposal-explicit-resource-management/#sec-getdisposemethod
    pub unsafe fn AsyncDisposeFromSyncDispose(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // Part of
        // https://tc39.es/proposal-explicit-resource-management/#sec-getdisposemethod
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposeFromSyncDispose(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposeFromSyncDispose(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If hint is async-dispose
    //   b. If GetMethod(V, @@asyncDispose) is undefined,
    //    i. If GetMethod(V, @@dispose) is not undefined, then
    //      1. Let closure be a new Abstract Closure with no parameters that
    //      captures method and performs the following steps when called:
    //        a. Let O be the this value.
    //        b. Let promiseCapability be ! NewPromiseCapability(%Promise%).
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
        Isolate::factory(isolate),
        DirectHandle::<Object>::new(),
    ));
    //        c. Let result be Completion(Call(method, O)).
    let sync_method = DirectHandle::<JSCallable>::internal_new_T_Isolate_ptr_8f423(
        internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<JSCallable>(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots::kMethod,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSCallable>(sync_method),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ));
    if !result.is_null() {
        //        e. Perform ? Call(promiseCapability.[[Resolve]], undefined, «
        //        undefined »).
        let isolate_2 = isolate;
        if JSPromise::Resolve(
            promise,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
    } else {
        let exception = Isolate::exception(isolate);
        if !Isolate::is_catchable_by_javascript(isolate, exception) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        //        d. IfAbruptRejectPromise(result, promiseCapability).
        Isolate::clear_internal_exception(isolate);
        Isolate::clear_pending_message(isolate);
        let isolate_3 = isolate;
        if JSPromise::Reject(promise, direct_handle_Object(exception, isolate), true).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    //        f. Return promiseCapability.[[Promise]].
    Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack
    pub unsafe fn AsyncDisposableStackConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kExplicitResourceManagement);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if !IsJSReceiver_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackConstructor_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 2. Let asyncDisposableStack be ? OrdinaryCreateFromConstructor(NewTarget,
    //    "%AsyncDisposableStack.prototype%", « [[AsyncDisposableState]],
    //    [[DisposeCapability]] »).
    let mut map = DirectHandle::<Map>::new();
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let async_disposable_stack = Factory::NewJSAsyncDisposableStack(Isolate::factory(isolate), map);
    // 3. Set asyncDisposableStack.[[AsyncDisposableState]] to pending.
    // 4. Set asyncDisposableStack.[[DisposeCapability]] to
    // NewDisposeCapability().
    JSDisposableStackBase::InitializeJSDisposableStackBase(
        isolate,
        DirectHandle::<JSDisposableStackBase>::new_T_669::<JSAsyncDisposableStack>(async_disposable_stack),
    );
    // 5. Return asyncDisposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(async_disposable_stack.internal_op_deref_const_6bcd5().base.base)
}

pub static Builtin_Impl_AsyncDisposableStackConstructor_kMethodName: rt::Const<[i8; 21]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack"));

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.use
    pub unsafe fn AsyncDisposableStackPrototypeUse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.use
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeUse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeUse(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !IsJSAsyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeUse_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSAsyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let value = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeUse_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Perform ?
    // AddDisposableResource(asyncDisposableStack.[[DisposeCapability]],
    // value, async-dispose).
    let mut method = DirectHandle::<Object>::new();
    let isolate_4 = isolate;
    if !JSDisposableStackBase::CheckValueAndGetDisposeMethod(isolate, value, dispose_method_hint::kAsyncDispose)
        .internal_To_T_const_289_0bbc7(&raw mut method)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSAsyncDisposableStack>(
            async_disposable_stack,
        ),
        DirectHandle::<Object>::new_T_669::<JSAny>(if IsNullOrUndefined(value.internal_op_deref_const_8c205().base) {
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            value
        }),
        method,
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kAsyncDispose,
    );
    // 5. Return value.
    value.internal_op_deref_const_8c205().base
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeUse_kMethodName: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.use"));

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.disposeAsync
    pub unsafe fn AsyncDisposableStackPrototypeDisposeAsync(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.disposeAsync
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeDisposeAsync(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeDisposeAsync(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let asyncDisposableStack be the this value.
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    // 2. Let promiseCapability be ! NewPromiseCapability(%Promise%).
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
        Isolate::factory(isolate),
        DirectHandle::<Object>::new(),
    ));
    // 3. If asyncDisposableStack does not have an [[AsyncDisposableState]]
    // internal slot, then
    if !IsJSAsyncDisposableStack(receiver.internal_op_deref_const_1a7e3()) {
        //    a. Perform ! Call(promiseCapability.[[Reject]], undefined, « a newly
        //    created TypeError object »).
        let isolate_2 = isolate;
        if JSPromise::Reject(
            promise,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(Factory::NewTypeError(
                Isolate::factory(isolate),
                message_template::kNotAnAsyncDisposableStack,
            )),
            true,
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        //   b. Return promiseCapability.[[Promise]].
        return Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base);
    }
    let async_disposable_stack = internal_Cast_T_SourceLocation_520_cef79::<Object, JSAsyncDisposableStack>(
        receiver,
        SourceLocation::CurrentIfDebug(),
    );
    // 4. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, then
    if JSDisposableStackBase::state(
        async_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        //    a. Perform ! Call(promiseCapability.[[Resolve]], undefined, «
        //    undefined »).
        let isolate_3 = isolate;
        if JSPromise::Resolve(
            promise,
            DirectHandle::<Object>::new_T_669::<ReadOnly<Undefined>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
                Undefined,
            >(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            )),
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        //    b. Return promiseCapability.[[Promise]].
        return Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base);
    }
    // 5. Set asyncDisposableStack.[[AsyncDisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        async_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 6. Let result be
    //   DisposeResources(asyncDisposableStack.[[DisposeCapability]],
    //   NormalCompletion(undefined)).
    // 7. IfAbruptRejectPromise(result, promiseCapability).
    // 8. Perform ! Call(promiseCapability.[[Resolve]], undefined, « result
    // »).
    // 9. Return promiseCapability.[[Promise]].
    if JSAsyncDisposableStack::NextDisposeAsyncIteration(
        isolate,
        DirectHandle::<JSDisposableStackBase>::new_T_669::<JSAsyncDisposableStack>(async_disposable_stack),
        promise,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-get-asyncdisposablestack.prototype.disposed
    pub unsafe fn AsyncDisposableStackPrototypeGetDisposed(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-get-asyncdisposablestack.prototype.disposed
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let AsyncdisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !IsJSAsyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSAsyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If AsyncdisposableStack.[[AsyncDisposableState]] is disposed, return
    // true.
    // 4. Otherwise, return false.
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            JSDisposableStackBase::state(
                async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
            ) == disposable_stack_state::kDisposed,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed_kMethodName: rt::Const<[i8; 44]> =
    rt::Const::new(rt::chars(b"get AsyncDisposableStack.prototype.disposed"));

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.adopt
    pub unsafe fn AsyncDisposableStackPrototypeAdopt(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.adopt
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeAdopt(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeAdopt(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let on_dispose_async = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !IsJSAsyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeAdopt_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSAsyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeAdopt_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. If IsCallable(onDisposeAsync) is false, throw a TypeError exception.
    if !IsCallable(on_dispose_async.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_4),
                    message_template::kNotCallable,
                    on_dispose_async,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 5. Let closure be a new Abstract Closure with no parameters that captures
    //    value and onDisposeAsync and performs the following steps when called:
    //      a. Return ? Call(onDisposeAsync, undefined, « value »).
    // 6. Let F be CreateBuiltinFunction(closure, 0, "", « »).
    // 7. Perform ?
    // AddDisposableResource(asyncDisposableStack.[[DisposeCapability]],
    //    undefined, async-dispose, F).
    // Instead of creating an abstract closure and a function, we pass
    // DisposeMethodCallType::kArgument so at the time of disposal, the value will
    // be passed as the argument to the method.
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSAsyncDisposableStack>(
            async_disposable_stack,
        ),
        value,
        on_dispose_async,
        dispose_method_call_type::kValueIsArgument,
        dispose_method_hint::kAsyncDispose,
    );
    // 8. Return value.
    value.internal_op_deref_const_1a7e3()
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeAdopt_kMethodName: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.adopt"));

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.defer
    pub unsafe fn AsyncDisposableStackPrototypeDefer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.defer
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeDefer(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeDefer(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let on_dispose_async = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !IsJSAsyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeDefer_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSAsyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    // ReferenceError exception.
    if JSDisposableStackBase::state(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeDefer_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. If IsCallable(onDisposeAsync) is false, throw a TypeError exception.
    if !IsCallable(on_dispose_async.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_4),
                    message_template::kNotCallable,
                    on_dispose_async,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 5. Perform ?
    // AddDisposableResource(asyncDisposableStack.[[DisposeCapability]],
    // undefined, async-dispose, onDisposeAsync).
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSAsyncDisposableStack>(
            async_disposable_stack,
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        on_dispose_async,
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kAsyncDispose,
    );
    // 6. Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeDefer_kMethodName: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.defer"));

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.move
    pub unsafe fn AsyncDisposableStackPrototypeMove(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.move
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeMove(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeMove(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !IsJSAsyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeMove_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSAsyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_AsyncDisposableStackPrototypeMove_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let newAsyncDisposableStack be ?
    //    OrdinaryCreateFromConstructor(%AsyncDisposableStack%,
    //    "%AsyncDisposableStack.prototype%", « [[AsyncDisposableState]],
    //     [[DisposeCapability]] »).
    // 5. Set newAsyncDisposableStack.[[AsyncDisposableState]] to pending.

    let constructor_function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        Context::GetNoCell(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            Context::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::initial_map(constructor_function.op_arrow()),
        isolate,
    );
    let new_async_disposable_stack = Factory::NewJSAsyncDisposableStack(Isolate::factory(isolate), map);
    // 6. Set newAsyncDisposableStack.[[DisposeCapability]] to
    //    asyncDisposableStack.[[DisposeCapability]].
    JSDisposableStackBase::set_stack(
        new_async_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::stack(
            async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        new_async_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::length(
            async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
        ),
    );
    JSDisposableStackBase::set_state(
        new_async_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kPending,
    );
    JSDisposableStackBase::set_error(
        new_async_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 7. Set asyncDisposableStack.[[DisposeCapability]] to
    // NewDisposeCapability().
    JSDisposableStackBase::set_stack(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        0,
    );
    JSDisposableStackBase::set_error(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 8. Set disposableStack.[[DisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        async_disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 9. Return newDisposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(new_async_disposable_stack.internal_op_deref_const_6bcd5().base.base)
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeMove_kMethodName: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.move"));
