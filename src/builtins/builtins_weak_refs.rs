// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-weak-refs.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle_HeapObject, DirectHandle_JSFinalizationRegistry, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_3f1e, Cast_HeapObject_Object_Handle};
use crate::src::objects::heap_object::IsJSFinalizationRegistry;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;

impl CppBuiltin {
    pub unsafe fn FinalizationRegistryUnregister(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_FinalizationRegistryUnregister(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_FinalizationRegistryUnregister(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"FinalizationRegistry.prototype.unregister".as_ptr();
    if !IsJSFinalizationRegistry(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let finalization_registry =
        Cast_3f1e(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let unregister_token = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    // 3. If CanBeHeldWeakly(unregisterToken) is false, throw a TypeError
    // exception.
    if !Object::CanBeHeldWeakly(unregister_token.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kInvalidWeakRefsUnregisterToken,
                    unregister_token,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let success = JSFinalizationRegistry::Unregister(
        DirectHandle_JSFinalizationRegistry::new_JSFinalizationRegistry(finalization_registry),
        DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            unregister_token,
            SourceLocation::CurrentIfDebug(),
        )),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(Isolate::factory(isolate) as *mut FactoryBase_Factory, success)
            .op_deref()
            .base
            .base,
    )
}
