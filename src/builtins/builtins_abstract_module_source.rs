// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-abstract-module-source.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::{IsJSReceiver, IsWasmModuleObject};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;

impl CppBuiltin {
    /// https://tc39.es/proposal-source-phase-imports/#sec-get-%abstractmodulesource%.prototype.@@tostringtag
    pub unsafe fn AbstractModuleSourceToStringTag(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-source-phase-imports/#sec-get-%abstractmodulesource%.prototype.@@tostringtag
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_AbstractModuleSourceToStringTag(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_AbstractModuleSourceToStringTag(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    // 2. If O is not an Object, return undefined.
    if !IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        );
    }
    // 3. Let sourceNameResult be Completion(HostGetModuleSourceName(O)).
    // 4. If sourceNameResult is an abrupt completion, return undefined.
    // 5. Let name be ! sourceNameResult.
    // 6. Assert: name is a String.
    // 7. Return name.

    // https://webassembly.github.io/esm-integration/js-api/index.html#hostgetmodulesourcename
    // Whenever a WebAssembly Module object is provided with a [[Module]] internal
    // slot, the string "WebAssembly.Module" is always returned.
    if IsWasmModuleObject(receiver.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_WebAssemblyModule_string_76269(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        );
    }
    // TODO(42204365): Implement host hook.
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff()
            .base
            .base,
    )
}
