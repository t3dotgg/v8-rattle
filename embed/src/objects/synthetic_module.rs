// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/synthetic-module-inl.h, src/objects/synthetic-module.cc, src/objects/synthetic-module.h
// What libv8.so has in another form than src/objects/synthetic_module.rs, or alone.

use super::*;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_promise::Promise;

impl SyntheticModule {
    /// Implements Synthetic Module Record's Evaluate concrete method:
    /// https://heycam.github.io/webidl/#smr-evaluate
    /// The callback may have been created through the deprecated
    /// v8::Module::LegacySyntheticModuleEvaluationSteps overload, in which case it
    /// actually returns a v8::MaybeLocal<v8::Value> and is called here through a
    /// mismatching signature. Both return types are pointer-sized, trivially
    /// copyable handle wrappers, so this is safe in practice, but it does trip
    /// CFI's and UBSan's indirect call checks.
    /// TODO(https://crbug.com/545375591): Remove DISABLE_CFI_ICALL once the
    /// deprecated overload is gone.
    pub unsafe fn evaluate(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::Linked as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // Module::evaluate returns the top-level capability of an already evaluated
        // or errored synthetic module.
        let evaluating = Module::transition_status_synthetic_module::<{ ModuleStatus::Evaluating as i32 }, _>(module);
        let evaluation_steps =
            function_cast(evaluating.evaluation_steps().foreign_address::<{ SYNTHETIC_MODULE_TAG }>());
        // Deliberately received as a v8::Local<v8::Value>: the deprecated callback
        // signature only promises a Promise, it doesn't guarantee one.
        let mut result = Local::<Value>::new();
        if !rt::same_bytes::<_, MaybeLocal<Promise>>(rt::known(evaluation_steps)(
            rt::same_bytes(Utils::to_local::<NativeContext, _, Context>(isolate.native_context())),
            rt::same_bytes(Utils::to_local_module(<DirectHandle<Module>>::from_direct_handle_synthetic_module(
                evaluating,
            ))),
        ))
        .to_local_2(result.p())
        {
            Module::record_error(isolate, evaluating, direct_handle_tagged(isolate.exception(), isolate));
            return MaybeDirectHandle::new();
        }
        let result_from_callback = Utils::open_direct_handle_data(result.deref().cast());
        check!(is_js_promise(result_from_callback.deref_object()), c"IsJSPromise(*result_from_callback)");
        let capability = cast::<JSPromise, Object, _, DirectHandle<JSPromise>>(result_from_callback);
        // The API contract is that the evaluation steps return a resolved promise on
        // success; the module's capability must settle with its status.
        let evaluated = Module::transition_status_synthetic_module::<{ ModuleStatus::Evaluated as i32 }, _>(evaluating);
        evaluated.set_top_level_capability(
            TaggedUnion::from_tagged(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(capability)
    }
}
