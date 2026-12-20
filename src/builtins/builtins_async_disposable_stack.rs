// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-disposable-stack.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, maybe_return,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{HeapObject, is_js_async_disposable_stack, is_js_receiver_heap_object};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::js_disposable_stack::{
    DisposableStackState, DisposeMethodCallType, DisposeMethodHint, JSAsyncDisposableStack, JSDisposableStackBase,
    async_disposable_stack_context_slots, async_dispose_from_sync_dispose_context_slots,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_null_or_undefined;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedObjectUnion, TaggedUndefinedReadOnly, TaggedUnion};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionJSFunctionJSBoundFunction};
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackOnFulfilled(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_async_disposable_stack_on_fulfilled(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_on_fulfilled(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle::<JSDisposableStackBase>::with_object(
        cast::<TaggedObject, Tagged<JSDisposableStackBase>, JSDisposableStackBase, Object>(Context::get_no_cell(
            Isolate::context(isolate).arrow(),
            async_disposable_stack_context_slots::STACK,
        )),
        isolate,
    );
    let promise = DirectHandle::<JSPromise>::with_object(
        cast::<TaggedObject, Tagged<JSPromise>, JSPromise, Object>(Context::get_no_cell(
            Isolate::context(isolate).arrow(),
            async_disposable_stack_context_slots::OUTER_PROMISE,
        )),
        isolate,
    );
    maybe_return!(
        JSAsyncDisposableStack::next_dispose_async_iteration(isolate, stack, promise),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn AsyncDisposableStackOnRejected(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_async_disposable_stack_on_rejected(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_on_rejected(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle::<JSDisposableStackBase>::with_object(
        cast::<TaggedObject, Tagged<JSDisposableStackBase>, JSDisposableStackBase, Object>(Context::get_no_cell(
            Isolate::context(isolate).arrow(),
            async_disposable_stack_context_slots::STACK,
        )),
        isolate,
    );
    let promise = DirectHandle::<JSPromise>::with_object(
        cast::<TaggedObject, Tagged<JSPromise>, JSPromise, Object>(Context::get_no_cell(
            Isolate::context(isolate).arrow(),
            async_disposable_stack_context_slots::OUTER_PROMISE,
        )),
        isolate,
    );
    let rejection_error = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    // (TODO:rezvan): Pass the correct pending message.
    let message = DirectHandle::<Object>::with_object_object(Isolate::pending_message(isolate), isolate);
    JSDisposableStackBase::handle_error_in_disposal(isolate, stack, rejection_error, message);
    maybe_return!(
        JSAsyncDisposableStack::next_dispose_async_iteration(isolate, stack, promise),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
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
        builtin_impl_async_dispose_from_sync_dispose(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_dispose_from_sync_dispose(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. If hint is async-dispose
    //   b. If GetMethod(V, @@asyncDispose) is undefined,
    //    i. If GetMethod(V, @@dispose) is not undefined, then
    //      1. Let closure be a new Abstract Closure with no parameters that
    //      captures method and performs the following steps when called:
    //        a. Let O be the this value.
    //        b. Let promiseCapability be ! NewPromiseCapability(%Promise%).
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    let promise = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
        Isolate::factory(isolate),
        DirectHandle::<Object>::new(),
    ));
    //        c. Let result be Completion(Call(method, O)).
    let sync_method = DirectHandle::<UnionJSFunctionJSBoundFunction>::with_object_tagged(
        cast::<TaggedObject, TaggedUnion<UnionJSFunctionJSBoundFunction>, UnionJSFunctionJSBoundFunction, Object>(
            Context::get_no_cell(
                Isolate::context(isolate).arrow(),
                async_dispose_from_sync_dispose_context_slots::METHOD,
            ),
        ),
        isolate,
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_callable(sync_method),
        receiver,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    if !result.is_null() {
        //        e. Perform ? Call(promiseCapability.[[Resolve]], undefined, «
        //        undefined »).
        if JSPromise::resolve(
            promise,
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>)),
        )
        .is_empty()
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else {
        let exception = Isolate::exception(isolate);
        if !Isolate::is_catchable_by_javascript(isolate, exception) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        //        d. IfAbruptRejectPromise(result, promiseCapability).
        Isolate::clear_internal_exception(isolate);
        Isolate::clear_pending_message(isolate);
        if JSPromise::reject(promise, direct_handle_tagged::<TaggedObject, Object>(exception, isolate), true).is_empty()
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    //        f. Return promiseCapability.[[Promise]].
    TaggedObject::from_tagged_impl(promise.deref().base.base)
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
        builtin_impl_async_disposable_stack_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::ExplicitResourceManagement);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if !is_js_receiver_heap_object(args.new_target().deref_heap_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::ConstructorNotFunction,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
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
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let new_target =
        DirectHandle::<JSReceiver>::from_handle(
            cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(args.new_target()),
        );
    assign_return_failure_on_exception_2!(
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target),
        isolate
    );
    let async_disposable_stack = Factory::new_js_async_disposable_stack(Isolate::factory(isolate), map);
    // 3. Set asyncDisposableStack.[[AsyncDisposableState]] to pending.
    // 4. Set asyncDisposableStack.[[DisposeCapability]] to
    // NewDisposeCapability().
    JSDisposableStackBase::initialize_js_disposable_stack_base(
        isolate,
        DirectHandle::<JSDisposableStackBase>::from_direct_handle_js_async_disposable_stack(async_disposable_stack),
    );
    // 5. Return asyncDisposableStack.
    TaggedObject::from_tagged_impl(async_disposable_stack.deref().base.base)
}

pub static METHOD_NAME: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"AsyncDisposableStack"));

impl CppBuiltin {
    /// https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.use
    pub unsafe fn AsyncDisposableStackPrototypeUse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-explicit-resource-management/#sec-asyncdisposablestack.prototype.use
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_async_disposable_stack_prototype_use(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_prototype_use(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !is_js_async_disposable_stack(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_USE_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSAsyncDisposableStack>,
        JSAsyncDisposableStack,
        UnionHeapNumberBigInt,
    >(args.receiver());
    let value = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(1));
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    reference_error exception.
    if matches!(
        JSDisposableStackBase::state(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
        DisposableStackState::Disposed
    ) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::DisposableStackIsDisposed,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_USE_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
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
    assign_return_failure_on_exception!(
        &raw mut method,
        JSDisposableStackBase::check_value_and_get_dispose_method(isolate, value, DisposeMethodHint::AsyncDispose),
        isolate
    );
    JSDisposableStackBase::add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::from_handle_js_async_disposable_stack(async_disposable_stack),
        DirectHandle::<Object>::from_direct_handle_js_any(if is_null_or_undefined(value.deref_3().base) {
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            value
        }),
        method,
        DisposeMethodCallType::ValueIsReceiver,
        DisposeMethodHint::AsyncDispose,
    );
    // 5. Return value.
    value.deref_3().base
}

pub static BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_USE_METHOD_NAME: rt::Const<[i8; 35]> =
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
        builtin_impl_async_disposable_stack_prototype_dispose_async(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_prototype_dispose_async(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let asyncDisposableStack be the this value.
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    // 2. Let promiseCapability be ! NewPromiseCapability(%Promise%).
    let promise = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
        Isolate::factory(isolate),
        DirectHandle::<Object>::new(),
    ));
    // 3. If asyncDisposableStack does not have an [[AsyncDisposableState]]
    // internal slot, then
    if !is_js_async_disposable_stack(receiver.deref_object()) {
        //    a. Perform ! Call(promiseCapability.[[Reject]], undefined, « a newly
        //    created type_error object »).
        if JSPromise::reject(
            promise,
            DirectHandle::<Object>::from_handle_js_object(Factory::new_type_error(
                Isolate::factory(isolate),
                MessageTemplate::NotAnAsyncDisposableStack,
            )),
            true,
        )
        .is_empty()
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        //   b. Return promiseCapability.[[Promise]].
        return TaggedObject::from_tagged_impl(promise.deref().base.base);
    }
    let async_disposable_stack =
        cast::<DirectHandle<Object>, DirectHandle<JSAsyncDisposableStack>, JSAsyncDisposableStack, Object>(receiver);
    // 4. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, then
    if matches!(
        JSDisposableStackBase::state(async_disposable_stack.arrow().arrow().arrow() as *const JSDisposableStackBase),
        DisposableStackState::Disposed
    ) {
        //    a. Perform ! Call(promiseCapability.[[Resolve]], undefined, «
        //    undefined »).
        if JSPromise::resolve(
            promise,
            DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
                TaggedUndefinedReadOnly,
                ReadOnly<Undefined>,
            >(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                isolate,
            )),
        )
        .is_empty()
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        //    b. Return promiseCapability.[[Promise]].
        return TaggedObject::from_tagged_impl(promise.deref().base.base);
    }
    // 5. Set asyncDisposableStack.[[AsyncDisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        async_disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
        DisposableStackState::Disposed,
    );
    // 6. Let result be
    //   dispose_resources(asyncDisposableStack.[[DisposeCapability]],
    //   NormalCompletion(undefined)).
    // 7. IfAbruptRejectPromise(result, promiseCapability).
    // 8. Perform ! Call(promiseCapability.[[Resolve]], undefined, « result
    // »).
    // 9. Return promiseCapability.[[Promise]].
    maybe_return!(
        JSAsyncDisposableStack::next_dispose_async_iteration(
            isolate,
            DirectHandle::<JSDisposableStackBase>::from_direct_handle_js_async_disposable_stack(async_disposable_stack),
            promise
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(promise.deref().base.base)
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
        builtin_impl_async_disposable_stack_prototype_get_disposed(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_prototype_get_disposed(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let AsyncdisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !is_js_async_disposable_stack(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_GET_DISPOSED_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSAsyncDisposableStack>,
        JSAsyncDisposableStack,
        UnionHeapNumberBigInt,
    >(args.receiver());
    // 3. If AsyncdisposableStack.[[AsyncDisposableState]] is disposed, return
    // true.
    // 4. Otherwise, return false.
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            matches!(
                JSDisposableStackBase::state(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
                DisposableStackState::Disposed
            ),
        )
        .deref()
        .base
        .base,
    )
}

pub static BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_GET_DISPOSED_METHOD_NAME: rt::Const<[i8; 44]> =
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
        builtin_impl_async_disposable_stack_prototype_adopt(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_prototype_adopt(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let on_dispose_async = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !is_js_async_disposable_stack(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_ADOPT_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSAsyncDisposableStack>,
        JSAsyncDisposableStack,
        UnionHeapNumberBigInt,
    >(args.receiver());
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    reference_error exception.
    if matches!(
        JSDisposableStackBase::state(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
        DisposableStackState::Disposed
    ) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::DisposableStackIsDisposed,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_ADOPT_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. If IsCallable(onDisposeAsync) is false, throw a TypeError exception.
    if !is_callable(on_dispose_async.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::NotCallable,
                    on_dispose_async,
                )
                .deref()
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
    // DisposeMethodCallType::Argument so at the time of disposal, the value will
    // be passed as the argument to the method.
    JSDisposableStackBase::add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::from_handle_js_async_disposable_stack(async_disposable_stack),
        value,
        on_dispose_async,
        DisposeMethodCallType::ValueIsArgument,
        DisposeMethodHint::AsyncDispose,
    );
    // 8. Return value.
    value.deref_object()
}

pub static BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_ADOPT_METHOD_NAME: rt::Const<[i8; 37]> =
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
        builtin_impl_async_disposable_stack_prototype_defer(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_prototype_defer(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let on_dispose_async = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !is_js_async_disposable_stack(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_DEFER_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSAsyncDisposableStack>,
        JSAsyncDisposableStack,
        UnionHeapNumberBigInt,
    >(args.receiver());
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    // reference_error exception.
    if matches!(
        JSDisposableStackBase::state(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
        DisposableStackState::Disposed
    ) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::DisposableStackIsDisposed,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_DEFER_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. If IsCallable(onDisposeAsync) is false, throw a TypeError exception.
    if !is_callable(on_dispose_async.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::NotCallable,
                    on_dispose_async,
                )
                .deref()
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
    JSDisposableStackBase::add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::from_handle_js_async_disposable_stack(async_disposable_stack),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        on_dispose_async,
        DisposeMethodCallType::ValueIsReceiver,
        DisposeMethodHint::AsyncDispose,
    );
    // 6. Return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub static BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_DEFER_METHOD_NAME: rt::Const<[i8; 37]> =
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
        builtin_impl_async_disposable_stack_prototype_move(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_async_disposable_stack_prototype_move(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let asyncDisposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(asyncDisposableStack,
    // [[AsyncDisposableState]]).
    if !is_js_async_disposable_stack(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_MOVE_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let async_disposable_stack = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSAsyncDisposableStack>,
        JSAsyncDisposableStack,
        UnionHeapNumberBigInt,
    >(args.receiver());
    // 3. If asyncDisposableStack.[[AsyncDisposableState]] is disposed, throw a
    //    reference_error exception.
    if matches!(
        JSDisposableStackBase::state(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
        DisposableStackState::Disposed
    ) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::DisposableStackIsDisposed,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_MOVE_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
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

    let constructor_function = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(Context::get_no_cell(
        Isolate::native_context(isolate).arrow().arrow() as *mut Context,
        ContextField::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
    ));
    let map = DirectHandle::<Map>::with_object(JSFunction::initial_map(constructor_function.arrow()), isolate);
    let new_async_disposable_stack = Factory::new_js_async_disposable_stack(Isolate::factory(isolate), map);
    // 6. Set newAsyncDisposableStack.[[DisposeCapability]] to
    //    asyncDisposableStack.[[DisposeCapability]].
    JSDisposableStackBase::set_stack(
        new_async_disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::stack(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        new_async_disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::length(async_disposable_stack.arrow().arrow() as *const JSDisposableStackBase),
    );
    JSDisposableStackBase::set_state(
        new_async_disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
        DisposableStackState::Pending,
    );
    JSDisposableStackBase::set_error(
        new_async_disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
        TaggedObjectUnion::from_tagged::<UninitializedHole>(
            FactoryBase::<Factory>::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
        ),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 7. Set asyncDisposableStack.[[DisposeCapability]] to
    // NewDisposeCapability().
    JSDisposableStackBase::set_stack(
        async_disposable_stack.arrow().arrow() as *mut JSDisposableStackBase,
        <Tagged<FixedArray>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(async_disposable_stack.arrow().arrow() as *mut JSDisposableStackBase, 0);
    JSDisposableStackBase::set_error(
        async_disposable_stack.arrow().arrow() as *mut JSDisposableStackBase,
        TaggedObjectUnion::from_tagged::<UninitializedHole>(
            FactoryBase::<Factory>::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
        ),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 8. Set disposableStack.[[DisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        async_disposable_stack.arrow().arrow() as *mut JSDisposableStackBase,
        DisposableStackState::Disposed,
    );
    // 9. Return newDisposableStack.
    TaggedObject::from_tagged_impl(new_async_disposable_stack.deref().base.base)
}

pub static BUILTIN_IMPL_ASYNC_DISPOSABLE_STACK_PROTOTYPE_MOVE_METHOD_NAME: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"AsyncDisposableStack.prototype.move"));
