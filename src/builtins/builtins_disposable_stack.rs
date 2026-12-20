// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-disposable-stack.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSDisposableStackBase, DirectHandle_JSFunction, DirectHandle_JSReceiver,
    DirectHandle_Map, DirectHandle_Object, HandleScope,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_JSFunction_Object_Tagged, Cast_JSReceiver_HeapObject_Handle, Cast_b6f3};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::IsJSSyncDisposableStack;
use crate::src::objects::js_disposable_stack::{
    JSDisposableStackBase, disposable_stack_resources_type, disposable_stack_state, dispose_method_call_type,
    dispose_method_hint,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::{IsCallable, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object, Tagged_Union_Object_Hole};
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn DisposableStackConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kExplicitResourceManagement);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    // 2. Let disposableStack be ? OrdinaryCreateFromConstructor(NewTarget,
    //    "%DisposableStack.prototype%", « [[DisposableState]],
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
    let disposable_stack = Factory::NewJSSyncDisposableStack(Isolate::factory(isolate), map);
    // 3. Set disposableStack.[[DisposableState]] to pending.
    // 4. Set disposableStack.[[DisposeCapability]] to NewDisposeCapability().
    JSDisposableStackBase::InitializeJSDisposableStackBase(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSSyncDisposableStack_DirectHandle_JSSyncDisposableStack(
            disposable_stack,
        ),
    );
    // 5. Return disposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(disposable_stack.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeUse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeUse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeUse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack.prototype.use".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    let disposable_stack = Cast_b6f3(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let value = DirectHandle_JSAny::new_JSAny(BuiltinArguments::at_JSAny(&raw const args, 1));
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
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
                        kMethodName,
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
    //    (a. If V is either null or undefined and hint is sync-dispose, then
    //       i. Return unused.)
    if IsNullOrUndefined(value.op_deref().base) {
        return value.op_deref().base;
    }
    let mut method = DirectHandle_Object::new();
    let isolate___3 = isolate;
    if !JSDisposableStackBase::CheckValueAndGetDisposeMethod(isolate, value, dispose_method_hint::kSyncDispose)
        .To_Object(&raw mut method)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSSyncDisposableStack(disposable_stack),
        DirectHandle_Object::new_JSAny_DirectHandle_JSAny(value),
        method,
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kSyncDispose,
    );
    // 5. Return value.
    value.op_deref().base
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeDispose(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeDispose(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeDispose(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack.prototype.dispose".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    let disposable_stack = Cast_b6f3(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If disposableStack.[[DisposableState]] is disposed, return undefined.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
        == disposable_stack_state::kDisposed
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // 4. Set disposableStack.[[DisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 5. Return ? DisposeResources(disposableStack.[[DisposeCapability]],
    //    NormalCompletion(undefined)).
    let mut result = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !JSDisposableStackBase::DisposeResources(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSSyncDisposableStack(disposable_stack),
        disposable_stack_resources_type::kAllSync,
    )
    .To_Object(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeGetDisposed(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeGetDisposed(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeGetDisposed(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"get DisposableStack.prototype.disposed".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    let disposable_stack = Cast_b6f3(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If disposableStack.[[DisposableState]] is disposed, return true.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
        == disposable_stack_state::kDisposed
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        );
    }
    // 4. Otherwise, return false.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeAdopt(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeAdopt(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeAdopt(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack.prototype.adopt".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    let on_dispose = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
    if !IsJSSyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    let disposable_stack = Cast_b6f3(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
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
                        kMethodName,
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
    // 4. If IsCallable(onDispose) is false, throw a TypeError exception.
    if !IsCallable(on_dispose.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___3),
                    message_template::kNotCallable,
                    on_dispose,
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
    //    value and onDispose and performs the following steps when called:
    //      a. Return ? Call(onDispose, undefined, « value »).
    // 6. Let F be CreateBuiltinFunction(closure, 0, "", « »).
    // 7. Perform ? AddDisposableResource(disposableStack.[[DisposeCapability]],
    //    undefined, sync-dispose, F).
    // Instead of creating an abstract closure and a function, we pass
    // DisposeMethodCallType::kArgument so at the time of disposal, the value will
    // be passed as the argument to the method.
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSSyncDisposableStack(disposable_stack),
        value,
        on_dispose,
        dispose_method_call_type::kValueIsArgument,
        dispose_method_hint::kSyncDispose,
    );
    // 8. Return value.
    value.op_deref()
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeDefer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeDefer(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeDefer(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack.prototype.defer".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let on_dispose = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    if !IsJSSyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    let disposable_stack = Cast_b6f3(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    // ReferenceError exception.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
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
                        kMethodName,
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
    // 4. If IsCallable(onDispose) is false, throw a TypeError exception.
    if !IsCallable(on_dispose.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___3),
                    message_template::kNotCallable,
                    on_dispose,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 5. Perform ? AddDisposableResource(disposableStack.[[DisposeCapability]],
    // undefined, sync-dispose, onDispose).
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle_JSDisposableStackBase::new_JSSyncDisposableStack(disposable_stack),
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        on_dispose,
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kSyncDispose,
    );
    // 6. Return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DisposableStackPrototypeMove(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeMove(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeMove(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack.prototype.move".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSyncDisposableStack(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        kMethodName,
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
    let disposable_stack = Cast_b6f3(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase)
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
                        kMethodName,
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
            Context::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let map =
        DirectHandle_Map::new_Tagged_Map_Isolate_ptr(JSFunction::initial_map(constructor_function.op_arrow()), isolate);
    let new_disposable_stack = Factory::NewJSSyncDisposableStack(Isolate::factory(isolate), map);
    // 6. Set newDisposableStack.[[DisposeCapability]] to
    //    disposableStack.[[DisposeCapability]].
    JSDisposableStackBase::set_stack(
        new_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::stack(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        new_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::length(disposable_stack.op_arrow().op_arrow() as *const JSDisposableStackBase),
    );
    JSDisposableStackBase::set_state(
        new_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kPending,
    );
    JSDisposableStackBase::set_error(
        new_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::new_UninitializedHole(
            FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_error_message(
        new_disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::new_UninitializedHole(
            FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 7. Set disposableStack.[[DisposeCapability]] to NewDisposeCapability().
    JSDisposableStackBase::set_stack(
        disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_FixedArray::new_ReadOnly_FixedArray(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array()),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase, 0);
    JSDisposableStackBase::set_error(
        disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::new_UninitializedHole(
            FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_error_message(
        disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::new_UninitializedHole(
            FactoryBase_Factory::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 8. Set disposableStack.[[DisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        disposable_stack.op_arrow().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 9. Return newDisposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(new_disposable_stack.op_deref().base.base)
}
