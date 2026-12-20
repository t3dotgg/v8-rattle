// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-weak-refs.cc

use std::ptr;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, throw_new_error_return_failure};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_finalization_registry};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
    pub unsafe fn FinalizationRegistryUnregister(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_finalization_registry(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let finalization_registry =
        cast::<JSFinalizationRegistry, JSAny, _, Handle<JSFinalizationRegistry>>(args.receiver());
    let unregister_token = args.at_or_undefined(isolate, 1);
    // 3. If CanBeHeldWeakly(unregisterToken) is false, throw a TypeError
    // exception.
    if !Object::can_be_held_weakly(unregister_token.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_handle(MessageTemplate::InvalidWeakRefsUnregisterToken, unregister_token)
        );
    }
    let success = JSFinalizationRegistry::unregister(
        DirectHandle::from_handle(finalization_registry),
        DirectHandle::from_handle(cast::<HeapObject, Object, _, Handle<HeapObject>>(unregister_token)),
        isolate,
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, success).deref().base.base,
    )
}
