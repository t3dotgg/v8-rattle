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
use crate::src::objects::heap_object::{is_js_receiver, is_wasm_module_object};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    /// https://tc39.es/proposal-source-phase-imports/#sec-get-%abstractmodulesource%.prototype.@@tostringtag
    pub unsafe fn AbstractModuleSourceToStringTag(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-source-phase-imports/#sec-get-%abstractmodulesource%.prototype.@@tostringtag
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_abstract_module_source_to_string_tag(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_abstract_module_source_to_string_tag(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    // 2. If O is not an Object, return undefined.
    if !is_js_receiver(receiver.deref_object()) {
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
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
    if is_wasm_module_object(receiver.deref_object()) {
        return TaggedObject::from_tagged_impl(
            FactoryBase::web_assembly_module_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base
                .base,
        );
    }
    // TODO(42204365): Implement host hook.
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            .deref()
            .base
            .base,
    )
}
