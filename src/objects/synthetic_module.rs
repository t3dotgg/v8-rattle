// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/synthetic-module-inl.h, src/objects/synthetic-module.cc, src/objects/synthetic-module.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_internal::SYNTHETIC_MODULE_TAG;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::common::globals::function_cast;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleSyntheticModule, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape};
use crate::src::objects::heap_object::{is_cell, is_js_promise};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{InState, Module, ModuleStatus};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntheticModule {
    pub base: Module,
    pub name: TaggedMember<String>,
    pub export_names: TaggedMember<FixedArray>,
    pub evaluation_steps: TaggedMember<Foreign>,
    pub host_defined_options: TaggedMember<Object>,
}

rt::derives!(SyntheticModule, base: Module);

impl SyntheticModule {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn name(&self) -> Tagged<String> { self.name.load() }

    #[inline]
    pub unsafe fn set_name(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.name.store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn export_names(&self) -> Tagged<FixedArray> { self.export_names.load() }

    #[inline]
    pub unsafe fn set_export_names(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.export_names.store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn evaluation_steps(&self) -> Tagged<Foreign> { self.evaluation_steps.load() }

    #[inline]
    pub unsafe fn set_evaluation_steps(&self, value: Tagged<Foreign>, mode: WriteBarrierMode) {
        self.evaluation_steps.store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn host_defined_options(&self) -> TaggedObject { self.host_defined_options.load_object() }

    #[inline]
    pub unsafe fn set_host_defined_options(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.host_defined_options.store_object(self.base.base.p(), value, mode);
    }

    /// Set module's exported value for the specified export_name to the specified
    /// export_value.  An error will be thrown if export_name is not one
    /// of the export_names that were supplied during module construction.
    /// Returns just(true) on success, Nothing<bool>() if an error was thrown.
    /// Implements SetSyntheticModuleBinding:
    /// https://heycam.github.io/webidl/#setsyntheticmoduleexport
    pub unsafe fn set_export(
        isolate: Ptr<Isolate>,
        module: DirectHandle<Self>,
        export_name: DirectHandle<String>,
        export_value: DirectHandle<Object, Handle<Object>>,
    ) -> Maybe<bool> {
        let exports = <DirectHandle<ObjectHashTable>>::with_object(module.exports(), isolate);
        let export_object = DirectHandle::<Object, Handle<Object>>::with_object_object(
            exports.lookup(DirectHandle::from_direct_handle(export_name)),
            isolate,
        );
        if !is_cell(export_object.deref_object()) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_reference_error_with_args_string_direct_handle(
                            MessageTemplate::ModuleExportUndefined,
                            export_name,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // Spec step 2: Set the mutable binding of export_name to export_value
        cast::<Cell, Object, _, Tagged<Cell>>(export_object.deref_object())
            .set_value(export_value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        just(true)
    }

    /// The following redundant method should be deleted when the deprecated
    /// version of v8::set_synthetic_module_export is removed.  It differs from
    /// set_export in that it crashes rather than throwing an error if the caller
    /// attempts to set an export_name that was not present during construction of
    /// the module.
    pub unsafe fn set_export_strict(
        isolate: Ptr<Isolate>,
        module: DirectHandle<Self>,
        export_name: DirectHandle<String>,
        export_value: DirectHandle<Object, Handle<Object>>,
    ) {
        let exports = <DirectHandle<ObjectHashTable>>::with_object(module.exports(), isolate);
        let export_object = DirectHandle::<Object, Handle<Object>>::with_object_object(
            exports.lookup(DirectHandle::from_direct_handle(export_name)),
            isolate,
        );
        check!(is_cell(export_object.deref_object()), c"IsCell(*export_object)");
        let set_export_result = Self::set_export(isolate, module, export_name, export_value);
        check!(set_export_result.from_just(), c"set_export_result.FromJust()");
    }

    /// Implements Synthetic Module Record's resolve_export concrete method:
    /// https://heycam.github.io/webidl/#smr-resolveexport
    pub unsafe fn resolve_export(
        isolate: Ptr<Isolate>,
        module: DirectHandleSyntheticModule,
        module_specifier: DirectHandle<String>,
        export_name: DirectHandle<String>,
        mut loc: MessageLocation,
        must_resolve: bool,
    ) -> MaybeHandle<Cell> {
        let object = Handle::<Object>::with_object_object(
            Module::exports(&module).lookup(DirectHandle::from_direct_handle(export_name)),
            isolate,
        );
        if is_cell(object.deref_object()) {
            return MaybeHandle::from_handle(cast::<Cell, Object, _, Handle_2<Cell>>(object));
        }
        if !must_resolve {
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        isolate.throw_at(
            DirectHandle::from_handle(isolate.factory().new_syntax_error_with_2_args_direct_handle_direct_handle(
                MessageTemplate::UnresolvableExport,
                module_specifier,
                export_name,
            )),
            loc.p(),
        );
        MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }

    /// Implements Synthetic Module Record's Instantiate concrete method :
    /// https://heycam.github.io/webidl/#smr-instantiate
    pub unsafe fn prepare_instantiate(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        context: Local<Context>,
    ) -> bool {
        let mut exports = Handle_2::with_object(module.exports(), isolate);
        let export_names = <DirectHandle<FixedArray>>::with_object(module.export_names(), isolate);
        // Spec step 7: For each export_name in module->export_names...
        let export_names_len = *Ptr::to(&mut export_names.ulength()).value_move();
        for i in 0..export_names_len {
            // Spec step 7.1: Create a new mutable binding for export_name.
            // Spec step 7.2: Initialize the new mutable binding to undefined.
            let cell = <DirectHandle<Cell>>::from_handle(isolate.factory().new_cell());
            let name = <DirectHandle<String>>::with_object(
                cast::<String, Object, _, Tagged<String>>(export_names.get(i)),
                isolate,
            );
            check!(
                is_the_hole_object(exports.lookup(DirectHandle::from_direct_handle(name))),
                c"IsTheHole(exports->Lookup(name))"
            );
            exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                isolate,
                exports,
                DirectHandle::from_direct_handle(name),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_cell(cell),
            );
        }
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        true
    }

    /// Second step of module instantiation.  No real work to do for SyntheticModule
    /// as there are no imports or indirect exports to resolve;
    /// just update status.
    pub unsafe fn finish_instantiate(
        isolate: Ptr<Isolate>,
        module: Handle_2<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
    ) -> bool {
        let linked = Module::transition_status::<{ ModuleStatus::Linked as i32 }, _, _>(module);
        // Ensure that if the namespace binding was created it is not empty.
        if !is_undefined(linked.module_namespace().base) {
            Module::get_module_namespace(isolate, Handle_2::from_handle(linked), ModuleImportPhase::Evaluation);
            // DCHECK(!IsUndefined(Cast<Cell>(linked->module_namespace())->value()));
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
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
        if !rt::known(evaluation_steps)(
            rt::same_bytes(Utils::to_local::<NativeContext, _, Context>(isolate.native_context())),
            rt::same_bytes(Utils::to_local_module(<DirectHandle<Module>>::from_direct_handle_synthetic_module(
                evaluating,
            ))),
        )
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
        // DCHECK_EQ(capability->status(), Promise::Fulfilled);
        let evaluated = Module::transition_status_synthetic_module::<{ ModuleStatus::Evaluated as i32 }, _>(evaluating);
        evaluated.set_top_level_capability(
            TaggedUnion::from_tagged(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(capability)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/synthetic_module.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
