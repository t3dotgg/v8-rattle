// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-abstract-module-source.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, HandleScope};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::heap_object::{IsJSReceiver, IsWasmModuleObject};
use crate::src::objects::tagged::Tagged_Object;

impl CppBuiltin {
    pub unsafe fn AbstractModuleSourceToStringTag(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    // 2. If O is not an Object, return undefined.
    if !IsJSReceiver(receiver.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                .op_deref()
                .base
                .base,
        );
    }
    // https://webassembly.github.io/esm-integration/js-api/index.html#hostgetmodulesourcename
    // Whenever a WebAssembly Module object is provided with a [[Module]] internal
    // slot, the string "WebAssembly.Module" is always returned.
    if IsWasmModuleObject(receiver.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::WebAssemblyModule_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                .op_deref()
                .base
                .base,
        );
    }
    // TODO(42204365): Implement host hook.
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
            .op_deref()
            .base
            .base,
    )
}
