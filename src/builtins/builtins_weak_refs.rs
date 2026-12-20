// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-weak-refs.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_finalization_registry};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::UnionHeapNumberBigInt;

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
    pub unsafe fn FinalizationRegistryUnregister(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_finalization_registry_unregister(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_finalization_registry_unregister(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"FinalizationRegistry.prototype.unregister".as_ptr();
    // 1. Let finalizationGroup be the this value.
    //
    // 2. Perform ? RequireInternalSlot(finalizationRegistry, [[Cells]]).
    if !is_js_finalization_registry(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let finalization_registry = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSFinalizationRegistry>,
        JSFinalizationRegistry,
        UnionHeapNumberBigInt,
    >(args.receiver());
    let unregister_token = args.at_or_undefined(isolate, 1);
    // 3. If CanBeHeldWeakly(unregisterToken) is false, throw a TypeError
    // exception.
    if !Object::can_be_held_weakly(unregister_token.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidWeakRefsUnregisterToken,
                    unregister_token,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let success = JSFinalizationRegistry::unregister(
        DirectHandle::<JSFinalizationRegistry>::from_handle(finalization_registry),
        DirectHandle::<HeapObject>::from_handle(cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(
            unregister_token,
        )),
        isolate,
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, success)
            .deref()
            .base
            .base,
    )
}
