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
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{HeapObject, IsJSSyncDisposableStack};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::js_disposable_stack::{
    JSDisposableStackBase, JSSyncDisposableStack, disposable_stack_resources_type, disposable_stack_state,
    dispose_method_call_type, dispose_method_hint,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Union_Object_Hole, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack
    pub unsafe fn DisposableStackConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kExplicitResourceManagement);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    // 2. Let disposableStack be ? OrdinaryCreateFromConstructor(NewTarget,
    //    "%DisposableStack.prototype%", « [[DisposableState]],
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
    let disposable_stack = Factory::NewJSSyncDisposableStack(Isolate::factory(isolate), map);
    // 3. Set disposableStack.[[DisposableState]] to pending.
    // 4. Set disposableStack.[[DisposeCapability]] to NewDisposeCapability().
    JSDisposableStackBase::InitializeJSDisposableStackBase(
        isolate,
        DirectHandle::<JSDisposableStackBase>::new_T_669::<JSSyncDisposableStack>(disposable_stack),
    );
    // 5. Return disposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(disposable_stack.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.use
    pub unsafe fn DisposableStackPrototypeUse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.use
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisposableStackPrototypeUse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisposableStackPrototypeUse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let kMethodName: *const i8 = c"DisposableStack.prototype.use".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !IsJSSyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    let disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let value = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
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
                        kMethodName,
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
    // 4. Perform ? AddDisposableResource(disposableStack.[[DisposeCapability]],
    // value, sync-dispose).

    //    (a. If V is either null or undefined and hint is sync-dispose, then
    //       i. Return unused.)
    if IsNullOrUndefined(value.internal_op_deref_const_8c205().base) {
        return value.internal_op_deref_const_8c205().base;
    }
    let mut method = DirectHandle::<Object>::new();
    let isolate_4 = isolate;
    if !JSDisposableStackBase::CheckValueAndGetDisposeMethod(isolate, value, dispose_method_hint::kSyncDispose)
        .internal_To_T_const_289_0bbc7(&raw mut method)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    JSDisposableStackBase::Add(
        isolate,
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSSyncDisposableStack>(disposable_stack),
        DirectHandle::<Object>::new_T_669::<JSAny>(value),
        method,
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kSyncDispose,
    );
    // 5. Return value.
    value.internal_op_deref_const_8c205().base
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
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !IsJSSyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    let disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If disposableStack.[[DisposableState]] is disposed, return undefined.
    if JSDisposableStackBase::state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // 4. Set disposableStack.[[DisposableState]] to disposed.
    JSDisposableStackBase::set_state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 5. Return ? DisposeResources(disposableStack.[[DisposeCapability]],
    //    NormalCompletion(undefined)).
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !JSDisposableStackBase::DisposeResources(
        isolate,
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSSyncDisposableStack>(disposable_stack),
        disposable_stack_resources_type::kAllSync,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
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
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !IsJSSyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    let disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If disposableStack.[[DisposableState]] is disposed, return true.
    if JSDisposableStackBase::state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
    ) == disposable_stack_state::kDisposed
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        );
    }
    // 4. Otherwise, return false.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
}

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.adopt
    pub unsafe fn DisposableStackPrototypeAdopt(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.adopt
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
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let on_dispose = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !IsJSSyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    let disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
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
                        kMethodName,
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
    // 4. If IsCallable(onDispose) is false, throw a TypeError exception.
    if !IsCallable(on_dispose.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_4),
                    message_template::kNotCallable,
                    on_dispose,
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
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSSyncDisposableStack>(disposable_stack),
        value,
        on_dispose,
        dispose_method_call_type::kValueIsArgument,
        dispose_method_hint::kSyncDispose,
    );
    // 8. Return value.
    value.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    /// https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.defer
    pub unsafe fn DisposableStackPrototypeDefer(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://arai-a.github.io/ecma262-compare/?pr=3000&id=sec-disposablestack.prototype.defer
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
    let on_dispose = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !IsJSSyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    let disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    // ReferenceError exception.
    if JSDisposableStackBase::state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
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
                        kMethodName,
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
    // 4. If IsCallable(onDispose) is false, throw a TypeError exception.
    if !IsCallable(on_dispose.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_4),
                    message_template::kNotCallable,
                    on_dispose,
                )
                .internal_op_deref_const_a21ff()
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
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_84c5b::<JSSyncDisposableStack>(disposable_stack),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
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
    // 1. Let disposableStack be the this value.
    // 2. Perform ? RequireInternalSlot(disposableStack, [[DisposableState]]).
    if !IsJSSyncDisposableStack(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kMethodName,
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
    let disposable_stack = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSyncDisposableStack>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If disposableStack.[[DisposableState]] is disposed, throw a
    //    ReferenceError exception.
    if JSDisposableStackBase::state(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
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
                        kMethodName,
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
    // 4. Let newDisposableStack be ?
    //    OrdinaryCreateFromConstructor(%DisposableStack%,
    //    "%DisposableStack.prototype%", « [[DisposableState]],
    //     [[DisposeCapability]] »).
    // 5. Set newDisposableStack.[[DisposableState]] to pending.

    let constructor_function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        Context::GetNoCell(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            Context::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::initial_map(constructor_function.op_arrow()),
        isolate,
    );
    let new_disposable_stack = Factory::NewJSSyncDisposableStack(Isolate::factory(isolate), map);
    // 6. Set newDisposableStack.[[DisposeCapability]] to
    //    disposableStack.[[DisposeCapability]].
    JSDisposableStackBase::set_stack(
        new_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::stack(
            disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        new_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        JSDisposableStackBase::length(
            disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *const JSDisposableStackBase
        ),
    );
    JSDisposableStackBase::set_state(
        new_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kPending,
    );
    JSDisposableStackBase::set_error(
        new_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_error_message(
        new_disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 7. Set disposableStack.[[DisposeCapability]] to NewDisposeCapability().
    JSDisposableStackBase::set_stack(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_length(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        0,
    );
    JSDisposableStackBase::set_error(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        Tagged_Union_Object_Hole::internal_new_T_674_97d97::<UninitializedHole>(
            FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    JSDisposableStackBase::set_error_message(
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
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
        disposable_stack.internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
        disposable_stack_state::kDisposed,
    );
    // 9. Return newDisposableStack.
    Tagged_Object::new_TaggedImpl_1_usize(new_disposable_stack.internal_op_deref_const_6bcd5().base.base)
}
