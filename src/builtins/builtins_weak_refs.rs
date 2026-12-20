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
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_object::{HeapObject, IsJSFinalizationRegistry};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
    pub unsafe fn FinalizationRegistryUnregister(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-finalization-registry.prototype.unregister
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
    // 1. Let finalizationGroup be the this value.
    //
    // 2. Perform ? RequireInternalSlot(finalizationRegistry, [[Cells]]).
    if !IsJSFinalizationRegistry(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let finalization_registry = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSFinalizationRegistry>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let unregister_token = args.atOrUndefined(isolate, 1);
    // 3. If CanBeHeldWeakly(unregisterToken) is false, throw a TypeError
    // exception.
    if !Object::CanBeHeldWeakly(unregister_token.internal_op_deref_const_2e33d()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(
                    Isolate::factory(isolate_3),
                    message_template::kInvalidWeakRefsUnregisterToken,
                    unregister_token,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let success = JSFinalizationRegistry::Unregister(
        DirectHandle::<JSFinalizationRegistry>::internal_new_T_674_f08ef(finalization_registry),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            HeapObject,
        >(
            unregister_token, SourceLocation::CurrentIfDebug()
        )),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            success,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}
