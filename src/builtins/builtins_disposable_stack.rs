// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-disposable-stack.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_2, assign_return_failure_on_exception_5, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::heap_object::{HeapObject, is_js_sync_disposable_stack};
use crate::src::objects::js_disposable_stack::{
    DisposableStackResourcesType, DisposableStackState, DisposeMethodCallType, DisposeMethodHint,
    JSDisposableStackBase, JSSyncDisposableStack,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack
    pub unsafe fn DisposableStackConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let method_name = c"DisposableStack".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::ExplicitResourceManagement);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::ConstructorNotFunction,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // 2. Let disposableStack be ? OrdinaryCreateFromConstructor(NewTarget,
    //    "%DisposableStack.prototype%", « [[DisposableState]],
    //    [[DisposeCapability]] »).
    let mut map = <DirectHandle<Map>>::new();
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let new_target = <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
        args.new_target(),
    ));
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    let disposable_stack = isolate.factory().new_js_sync_disposable_stack(map);
    // 3. Set disposableStack.[[DisposableState]] to pending.
    // 4. Set disposableStack.[[DisposeCapability]] to NewDisposeCapability().
    JSDisposableStackBase::initialize_js_disposable_stack_base(
        isolate,
        <DirectHandle<JSDisposableStackBase>>::from_direct_handle_js_sync_disposable_stack(disposable_stack),
    );
    // 5. Return disposableStack.
    TaggedObject::from_tagged_impl(disposable_stack.deref().base.base)
}

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.use
    pub unsafe fn DisposableStackPrototypeUse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.use
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_prototype_use(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_prototype_use(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"DisposableStack.prototype.use".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !is_js_sync_disposable_stack(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let disposable_stack = cast::<JSSyncDisposableStack, JSAny, _, Handle_2<JSSyncDisposableStack>>(args.receiver());
    let value = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<Handle<JSAny>>(1));
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    reference_error exception.
    if matches!(disposable_stack.state(), DisposableStackState::Disposed) {
        throw_new_error_return_failure!(
            isolate,
            new_reference_error_with_args_string_handle(
                MessageTemplate::DisposableStackIsDisposed,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // 4. Perform ? AddDisposableResource(disposableStack.[[DisposeCapability]],
    // value, sync-dispose).

    //    (a. If V is either null or undefined and hint is sync-dispose, then
    //       i. Return unused.)
    if is_null_or_undefined(value.deref().base) {
        return value.deref().base;
    }
    let mut method = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        method.p(),
        JSDisposableStackBase::check_value_and_get_dispose_method(isolate, value, DisposeMethodHint::SyncDispose)
    );
    JSDisposableStackBase::add(
        isolate,
        <DirectHandle<JSDisposableStackBase>>::from_handle_js_sync_disposable_stack(disposable_stack),
        DirectHandle::from_direct_handle_js_any(value),
        method,
        DisposeMethodCallType::ValueIsReceiver,
        DisposeMethodHint::SyncDispose,
    );
    // 5. Return value.
    value.deref().base
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeDispose(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_prototype_dispose(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_prototype_dispose(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"DisposableStack.prototype.dispose".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !is_js_sync_disposable_stack(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let disposable_stack = cast::<JSSyncDisposableStack, JSAny, _, Handle_2<JSSyncDisposableStack>>(args.receiver());
    // 3. If disposableStack.[[DisposableState]] is disposed, return undefined.
    if matches!(disposable_stack.state(), DisposableStackState::Disposed) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // 4. Set disposableStack.[[DisposableState]] to disposed.
    disposable_stack.set_state(DisposableStackState::Disposed);
    // 5. Return ? DisposeResources(disposableStack.[[DisposeCapability]],
    //    NormalCompletion(undefined)).
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        result.p(),
        JSDisposableStackBase::dispose_resources(
            isolate,
            <DirectHandle<JSDisposableStackBase>>::from_handle_js_sync_disposable_stack(disposable_stack),
            DisposableStackResourcesType::AllSync
        )
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeGetDisposed(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_prototype_get_disposed(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_prototype_get_disposed(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get DisposableStack.prototype.disposed".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !is_js_sync_disposable_stack(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let disposable_stack = cast::<JSSyncDisposableStack, JSAny, _, Handle_2<JSSyncDisposableStack>>(args.receiver());
    // 3. If disposableStack.[[DisposableState]] is disposed, return true.
    if matches!(disposable_stack.state(), DisposableStackState::Disposed) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base);
    }
    // 4. Otherwise, return false.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.adopt
    pub unsafe fn DisposableStackPrototypeAdopt(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.adopt
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_prototype_adopt(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_prototype_adopt(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"DisposableStack.prototype.adopt".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    let on_dispose = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(2));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !is_js_sync_disposable_stack(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let disposable_stack = cast::<JSSyncDisposableStack, JSAny, _, Handle_2<JSSyncDisposableStack>>(args.receiver());
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    reference_error exception.
    if matches!(disposable_stack.state(), DisposableStackState::Disposed) {
        throw_new_error_return_failure!(
            isolate,
            new_reference_error_with_args_string_handle(
                MessageTemplate::DisposableStackIsDisposed,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // 4. If IsCallable(onDispose) is false, throw a TypeError exception.
    if !is_callable(on_dispose.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::NotCallable, on_dispose)
        );
    }
    // 5. Let closure be a new Abstract Closure with no parameters that captures
    //    value and onDispose and performs the following steps when called:
    //      a. Return ? Call(onDispose, undefined, « value »).
    // 6. Let F be CreateBuiltinFunction(closure, 0, "", « »).
    // 7. Perform ? AddDisposableResource(disposableStack.[[DisposeCapability]],
    //    undefined, sync-dispose, F).
    // Instead of creating an abstract closure and a function, we pass
    // DisposeMethodCallType::Argument so at the time of disposal, the value will
    // be passed as the argument to the method.
    JSDisposableStackBase::add(
        isolate,
        <DirectHandle<JSDisposableStackBase>>::from_handle_js_sync_disposable_stack(disposable_stack),
        value,
        on_dispose,
        DisposeMethodCallType::ValueIsArgument,
        DisposeMethodHint::SyncDispose,
    );
    // 8. Return value.
    value.deref_object()
}

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.defer
    pub unsafe fn DisposableStackPrototypeDefer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.defer
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_prototype_defer(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_prototype_defer(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"DisposableStack.prototype.defer".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let on_dispose = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !is_js_sync_disposable_stack(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let disposable_stack = cast::<JSSyncDisposableStack, JSAny, _, Handle_2<JSSyncDisposableStack>>(args.receiver());
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    // reference_error exception.
    if matches!(disposable_stack.state(), DisposableStackState::Disposed) {
        throw_new_error_return_failure!(
            isolate,
            new_reference_error_with_args_string_handle(
                MessageTemplate::DisposableStackIsDisposed,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // 4. If IsCallable(onDispose) is false, throw a TypeError exception.
    if !is_callable(on_dispose.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::NotCallable, on_dispose)
        );
    }
    // 5. Perform ? AddDisposableResource(disposableStack.[[DisposeCapability]],
    // undefined, sync-dispose, onDispose).
    JSDisposableStackBase::add(
        isolate,
        <DirectHandle<JSDisposableStackBase>>::from_handle_js_sync_disposable_stack(disposable_stack),
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
        on_dispose,
        DisposeMethodCallType::ValueIsReceiver,
        DisposeMethodHint::SyncDispose,
    );
    // 6. Return undefined.
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeMove(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_disposable_stack_prototype_move(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_disposable_stack_prototype_move(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"DisposableStack.prototype.move".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !is_js_sync_disposable_stack(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let disposable_stack = cast::<JSSyncDisposableStack, JSAny, _, Handle_2<JSSyncDisposableStack>>(args.receiver());
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    reference_error exception.
    if matches!(disposable_stack.state(), DisposableStackState::Disposed) {
        throw_new_error_return_failure!(
            isolate,
            new_reference_error_with_args_string_handle(
                MessageTemplate::DisposableStackIsDisposed,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // 4. Let newDisposableStack be ?
    //    OrdinaryCreateFromConstructor(%DisposableStack%,
    //    "%DisposableStack.prototype%", « [[DisposableState]],
    //     [[DisposeCapability]] »).
    // 5. Set newDisposableStack.[[DisposableState]] to pending.

    let constructor_function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(
        isolate.native_context().get_no_cell(ContextField::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32),
    );
    let map = <DirectHandle<Map>>::with_object(constructor_function.initial_map(), isolate);
    let new_disposable_stack = isolate.factory().new_js_sync_disposable_stack(map);
    // 6. Set newDisposableStack.[[DisposeCapability]] to
    //    disposableStack.[[DisposeCapability]].
    new_disposable_stack.set_stack(disposable_stack.stack(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    new_disposable_stack.set_length(disposable_stack.length());
    new_disposable_stack.set_state(DisposableStackState::Pending);
    new_disposable_stack.set_error(
        TaggedUnion::from_tagged(isolate.factory().uninitialized_value().deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    new_disposable_stack.set_error_message(
        TaggedUnion::from_tagged(isolate.factory().uninitialized_value().deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 7. Set disposableStack.[[DisposeCapability]] to NewDisposeCapability().
    disposable_stack.set_stack(
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    disposable_stack.set_length(0);
    disposable_stack.set_error(
        TaggedUnion::from_tagged(isolate.factory().uninitialized_value().deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    disposable_stack.set_error_message(
        TaggedUnion::from_tagged(isolate.factory().uninitialized_value().deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 8. Set disposableStack.[[DisposableState]] to disposed.
    disposable_stack.set_state(DisposableStackState::Disposed);
    // 9. Return newDisposableStack.
    TaggedObject::from_tagged_impl(new_disposable_stack.deref().base.base)
}
