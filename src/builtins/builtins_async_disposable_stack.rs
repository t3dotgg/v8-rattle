// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-disposable-stack.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSCallable, DirectHandle_JSDisposableStackBase, DirectHandle_JSFunction,
    DirectHandle_JSPromise, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Object, HandleScope,
    direct_handle_Object, direct_handle_ReadOnly_Undefined,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_2f38, Cast_4d34, Cast_8d50, Cast_JSCallable_Object_Tagged, Cast_JSFunction_Object_Tagged,
    Cast_JSPromise_Object_Tagged, Cast_JSReceiver_HeapObject_Handle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::{IsJSAsyncDisposableStack, IsJSReceiver_Tagged_HeapObject};
use crate::src::objects::js_disposable_stack::{
    JSAsyncDisposableStack, JSDisposableStackBase, disposable_stack_state, dispose_method_call_type,
    dispose_method_hint, js_disposable_stack_base_async_disposable_stack_context_slots,
    js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::{IsCallable, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsNullOrUndefined;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object, Tagged_Union_Object_Hole};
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
    let stack = DirectHandle_JSDisposableStackBase::new(
        Cast_2f38(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kStack,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
        Cast_JSPromise_Object_Tagged(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kOuterPromise,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if JSAsyncDisposableStack::NextDisposeAsyncIteration(isolate, stack, promise).IsEmpty() {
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
    let stack = DirectHandle_JSDisposableStackBase::new(
        Cast_2f38(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kStack,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
        Cast_JSPromise_Object_Tagged(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_disposable_stack_context_slots::kOuterPromise,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let rejection_error = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    // (TODO:rezvan): Pass the correct pending message.
    let message = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::pending_message(isolate), isolate);
    JSDisposableStackBase::HandleErrorInDisposal(isolate, stack, rejection_error, message);
    if JSAsyncDisposableStack::NextDisposeAsyncIteration(isolate, stack, promise).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn AsyncDisposeFromSyncDispose(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    let promise = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
        Isolate::factory(isolate),
        DirectHandle_Object::new(),
    ));
    //        c. Let result be Completion(Call(method, O)).
    let sync_method = DirectHandle_JSCallable::new(
        Cast_JSCallable_Object_Tagged(
            Context::GetNoCell(
                Isolate::context(isolate).op_arrow(),
                js_disposable_stack_base_async_dispose_from_sync_dispose_context_slots::kMethod,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
        isolate,
        DirectHandle_Object::new_JSCallable(sync_method),
        receiver,
        Vector_const_DirectHandle_Object::new(),
    ));
    if !result.is_null() {
        let isolate__ = isolate;
        if JSPromise::Resolve(
            promise,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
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
        let isolate___2 = isolate;
        if JSPromise::Reject(promise, direct_handle_Object(exception, isolate), true).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    //        f. Return promiseCapability.[[Promise]].
    Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    if !IsJSReceiver_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackConstructor_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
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
    let mut map = DirectHandle_Map::new();
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let async_disposable_stack = Factory::NewJSAsyncDisposableStack(Isolate::factory(isolate), map);
    // 3. Set asyncDisposableStack.[[AsyncDisposableState]] to pending.
    // 4. Set asyncDisposableStack.[[DisposeCapability]] to
    // NewDisposeCapability().
    JSDisposableStackBase::InitializeJSDisposableStackBase(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSAsyncDisposableStack_DirectHandle_JSAsyncDisposableStack(
            async_disposable_stack,
        ),
    );
    // 5. Return asyncDisposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(async_disposable_stack.op_deref().base.base)
}

pub static Builtin_Impl_AsyncDisposableStackConstructor_kMethodName: rt::Const<[i8; 21]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack"));

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackPrototypeUse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeUse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeUse(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSAsyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeUse_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack =
        Cast_8d50(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let value = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 1));
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
        == disposable_stack_state::kDisposed
    {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeUse_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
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
    let mut method = DirectHandle_Object::new();
    let isolate___3 = isolate;
    if !JSDisposableStackBase::CheckValueAndGetDisposeMethod(isolate, value, dispose_method_hint::kAsyncDispose)
        .To_Object(&raw mut method)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSAsyncDisposableStack(async_disposable_stack),
        DirectHandle_Object::new_JSAny_DirectHandle_JSAny(if IsNullOrUndefined(value.op_deref().base) {
            DirectHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ))
        } else {
            value
        }),
        method,
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kAsyncDispose,
    );
    // 5. Return value.
    value.op_deref().base
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeUse_kMethodName: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.use"));

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackPrototypeDisposeAsync(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    // 2. Let promiseCapability be ! NewPromiseCapability(%Promise%).
    let promise = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
        Isolate::factory(isolate),
        DirectHandle_Object::new(),
    ));
    // 3. If asyncDisposableStack does not have an [[AsyncDisposableState]]
    // internal slot, then
    if !IsJSAsyncDisposableStack(receiver.op_deref()) {
        let isolate__ = isolate;
        if JSPromise::Reject(
            promise,
            DirectHandle_Object::new_JSObject(Factory::NewTypeError(
                Isolate::factory(isolate),
                message_template::kNotAnAsyncDisposableStack,
            )),
            true,
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        //   b. Return promiseCapability.[[Promise]].
        return Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base);
    }
    let async_disposable_stack = Cast_4d34(receiver, SourceLocation::CurrentIfDebug());
    // 4. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, then
    if JSDisposableStackBase::state(
        async_disposable_stack.op_arrow().op_arrow().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        let isolate___2 = isolate;
        if JSPromise::Resolve(
            promise,
            DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                isolate,
            )),
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        //    b. Return promiseCapability.[[Promise]].
        return Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base);
    }
    // 5. Set asyncDisposableStack.[[AsyncDisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        async_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    if JSAsyncDisposableStack::NextDisposeAsyncIteration(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSAsyncDisposableStack_DirectHandle_JSAsyncDisposableStack(
            async_disposable_stack,
        ),
        promise,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackPrototypeGetDisposed(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSAsyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack =
        Cast_8d50(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If AsyncdisposableStack.[[AsyncDisposableState]] is disposed, return
    // true.
    // 4. Otherwise, return false.
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            JSDisposableStackBase::state(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
                == disposable_stack_state::kDisposed,
        )
        .op_deref()
        .base
        .base,
    )
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeGetDisposed_kMethodName: rt::Const<[i8; 44]> =
    rt::Const::new(rt::chars(b"get AsyncDisposableStack.prototype.disposed"));

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackPrototypeAdopt(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeAdopt(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeAdopt(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let on_dispose_async = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    if !IsJSAsyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeAdopt_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack =
        Cast_8d50(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
        == disposable_stack_state::kDisposed
    {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeAdopt_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. If IsCallable(onDisposeAsync) is false, throw a TypeError exception.
    if !IsCallable(on_dispose_async.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___3),
                    message_template::kNotCallable,
                    on_dispose_async,
                )
                .op_deref()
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
        DirectHandle_JSDisposableStackBase::new_JSAsyncDisposableStack(async_disposable_stack),
        value,
        on_dispose_async,
        dispose_method_call_type::kValueIsArgument,
        dispose_method_hint::kAsyncDispose,
    );
    // 8. Return value.
    value.op_deref()
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeAdopt_kMethodName: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.adopt"));

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackPrototypeDefer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeDefer(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeDefer(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let on_dispose_async = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    if !IsJSAsyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeDefer_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack =
        Cast_8d50(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    // ReferenceError exception.
    if JSDisposableStackBase::state(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
        == disposable_stack_state::kDisposed
    {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeDefer_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. If IsCallable(onDisposeAsync) is false, throw a TypeError exception.
    if !IsCallable(on_dispose_async.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___3),
                    message_template::kNotCallable,
                    on_dispose_async,
                )
                .op_deref()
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
        DirectHandle_JSDisposableStackBase::new_JSAsyncDisposableStack(async_disposable_stack),
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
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
    pub unsafe fn AsyncDisposableStackPrototypeMove(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AsyncDisposableStackPrototypeMove(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AsyncDisposableStackPrototypeMove(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSAsyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeMove_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack =
        Cast_8d50(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
        == disposable_stack_state::kDisposed
    {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kDisposableStackIsDisposed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_AsyncDisposableStackPrototypeMove_kMethodName.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let constructor_function = Cast_JSFunction_Object_Tagged(
        Context::GetNoCell(
            Isolate::native_context(isolate).op_arrow().op_arrow() as *mut Context,
            Context::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let map =
        DirectHandle_Map::new_Tagged_Map_Isolate_ptr(JSFunction::initial_map(constructor_function.op_arrow()), isolate);
    let new_async_disposable_stack = Factory::NewJSAsyncDisposableStack(Isolate::factory(isolate), map);
    // 6. Set newAsyncDisposableStack.[[DisposeCapability]] to
    //    asyncDisposableStack.[[DisposeCapability]].
    JSDisposableStackBase::set_stack(
        new_async_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::stack(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        new_async_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::length(async_disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase),
    );
    JSDisposableStackBase::set_state(
        new_async_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kPending,
    );
    JSDisposableStackBase::set_error(
        new_async_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::new_UninitializedHole(
            FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 7. Set asyncDisposableStack.[[DisposeCapability]] to
    // NewDisposeCapability().
    JSDisposableStackBase::set_stack(
        async_disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_FixedArray::new_ReadOnly_FixedArray(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array()),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(async_disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase, 0);
    JSDisposableStackBase::set_error(
        async_disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::new_UninitializedHole(
            FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 8. Set disposableStack.[[DisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        async_disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 9. Return newDisposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(new_async_disposable_stack.op_deref().base.base)
}

pub static Builtin_Impl_AsyncDisposableStackPrototypeMove_kMethodName: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.move"));
