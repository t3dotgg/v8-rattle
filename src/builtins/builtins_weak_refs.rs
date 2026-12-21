// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-weak-refs.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, throw_new_error_return_failure};
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_finalization_registry};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
    pub unsafe fn FinalizationRegistryUnregister(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_finalization_registry_unregister(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_finalization_registry_unregister(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name = c"FinalizationRegistry.prototype.unregister".p();
    // 1. Let finalizationGroup be the this value.
    //
    // 2. Perform ? RequireInternalSlot(finalizationRegistry, [[Cells]]).
    if !is_js_finalization_registry(args.receiver().deref().base) {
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
    let finalization_registry =
        cast::<JSFinalizationRegistry, JSAny, _, Handle_2<JSFinalizationRegistry>>(args.receiver());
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
        DirectHandle::from_handle(cast::<HeapObject, Object, _, Handle_2<HeapObject>>(unregister_token)),
        isolate,
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(success).deref().base.base)
}
