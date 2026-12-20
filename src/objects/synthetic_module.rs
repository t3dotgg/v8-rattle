// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/synthetic-module-inl.h, src/objects/synthetic-module.cc, src/objects/synthetic-module.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_internal::SYNTHETIC_MODULE_TAG;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, just};
use crate::include::v8_promise::Promise;
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::common::globals::function_cast;
use crate::src::copies::include::v8_maybe::nothing_bool;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleSyntheticModule, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape};
use crate::src::objects::heap_object::{is_cell, is_js_promise};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{InState, Module, ModuleStatus};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntheticModule {
    pub base: Module,
    pub name: TaggedMember<String>,
    pub export_names: TaggedMember<FixedArray>,
    pub evaluation_steps: TaggedMember<Foreign>,
    pub host_defined_options: TaggedMember<Object>,
}

impl SyntheticModule {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged<String> { (*this).name.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).name, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn export_names(this: *const Self) -> Tagged<FixedArray> { (*this).export_names.load() }

    #[inline]
    pub unsafe fn set_export_names(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).export_names, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn evaluation_steps(this: *const Self) -> Tagged<Foreign> { (*this).evaluation_steps.load() }

    #[inline]
    pub unsafe fn set_evaluation_steps(this: *mut Self, value: Tagged<Foreign>, mode: WriteBarrierMode) {
        <TaggedMember<Foreign>>::store(&raw mut (*this).evaluation_steps, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> TaggedObject { (*this).host_defined_options.load_object() }

    #[inline]
    pub unsafe fn set_host_defined_options(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).host_defined_options,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// Set module's exported value for the specified export_name to the specified
    /// export_value.  An error will be thrown if export_name is not one
    /// of the export_names that were supplied during module construction.
    /// Returns just(true) on success, Nothing<bool>() if an error was thrown.
    /// Implements SetSyntheticModuleBinding:
    /// https://heycam.github.io/webidl/#setsyntheticmoduleexport
    pub unsafe fn set_export(
        isolate: *mut Isolate,
        module: DirectHandle<Self>,
        export_name: DirectHandle<String>,
        export_value: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let exports = DirectHandle::<ObjectHashTable>::with_object(
            Module::exports(module.arrow().arrow().arrow() as *const Module),
            isolate,
        );
        let export_object = DirectHandle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                exports.arrow().arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle(export_name),
            ),
            isolate,
        );
        if !is_cell(export_object.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_reference_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::ModuleExportUndefined,
                        export_name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return nothing_bool();
        }
        // Spec step 2: Set the mutable binding of export_name to export_value
        Cell::set_value(
            cast::<TaggedObject, Tagged<Cell>, Cell, Object>(export_object.deref_object()).arrow(),
            export_value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        just::<bool>(true)
    }

    /// The following redundant method should be deleted when the deprecated
    /// version of v8::set_synthetic_module_export is removed.  It differs from
    /// set_export in that it crashes rather than throwing an error if the caller
    /// attempts to set an export_name that was not present during construction of
    /// the module.
    pub unsafe fn set_export_strict(
        isolate: *mut Isolate,
        module: DirectHandle<Self>,
        export_name: DirectHandle<String>,
        export_value: DirectHandle<Object>,
    ) {
        let exports = DirectHandle::<ObjectHashTable>::with_object(
            Module::exports(module.arrow().arrow().arrow() as *const Module),
            isolate,
        );
        let export_object = DirectHandle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                exports.arrow().arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle(export_name),
            ),
            isolate,
        );
        check!(is_cell(export_object.deref_object()), c"IsCell(*export_object)");
        let set_export_result = Self::set_export(isolate, module, export_name, export_value);
        check!(Maybe::<bool>::from_just(&raw const set_export_result), c"set_export_result.FromJust()");
    }

    /// Implements Synthetic Module Record's resolve_export concrete method:
    /// https://heycam.github.io/webidl/#smr-resolveexport
    pub unsafe fn resolve_export(
        isolate: *mut Isolate,
        module: DirectHandleSyntheticModule,
        module_specifier: DirectHandle<String>,
        export_name: DirectHandle<String>,
        mut loc: MessageLocation,
        must_resolve: bool,
    ) -> MaybeHandle<Cell> {
        let object = Handle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                Module::exports(module.arrow().arrow().arrow() as *const Module).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle(export_name),
            ),
            isolate,
        );
        if is_cell(object.deref_object()) {
            return MaybeHandle::from_handle::<Cell>(cast::<Handle<Object>, Handle<Cell>, Cell, Object>(object));
        }
        if !must_resolve {
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        Isolate::throw_at(
            isolate,
            DirectHandle::<JSObject>::from_handle(Factory::new_syntax_error_with_2_args_direct_handle_direct_handle(
                Isolate::factory(isolate),
                MessageTemplate::UnresolvableExport,
                module_specifier,
                export_name,
            )),
            &raw mut loc,
        );
        MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }

    /// Implements Synthetic Module Record's Instantiate concrete method :
    /// https://heycam.github.io/webidl/#smr-instantiate
    pub unsafe fn prepare_instantiate(
        isolate: *mut Isolate,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        context: Local<Context>,
    ) -> bool {
        let mut exports = Handle::<ObjectHashTable>::with_object(
            Module::exports(module.arrow().arrow().arrow() as *const Module),
            isolate,
        );
        let export_names = DirectHandle::<FixedArray>::with_object(
            Self::export_names(module.arrow().arrow().arrow() as *const Self),
            isolate,
        );
        // Spec step 7: For each export_name in module->export_names...
        let export_names_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            export_names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..export_names_len {
            // Spec step 7.1: Create a new mutable binding for export_name.
            // Spec step 7.2: Initialize the new mutable binding to undefined.
            let cell = DirectHandle::<Cell>::from_handle(Factory::new_cell(Isolate::factory(isolate)));
            let name = DirectHandle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    export_names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                isolate,
            );
            check!(
                is_the_hole_object(ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                    exports.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::from_direct_handle(name)
                )),
                c"IsTheHole(exports->Lookup(name))"
            );
            exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                isolate,
                exports,
                DirectHandle::<Object>::from_direct_handle(name),
                DirectHandle::<Object>::from_direct_handle_cell(cell),
            );
        }
        InState::<Self, { ModuleStatus::PreLinking as i32 }>::set_exports(
            module.arrow().arrow().arrow(),
            exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        true
    }

    /// Second step of module instantiation.  No real work to do for SyntheticModule
    /// as there are no imports or indirect exports to resolve;
    /// just update status.
    pub unsafe fn finish_instantiate(
        isolate: *mut Isolate,
        module: Handle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
    ) -> bool {
        let linked =
            Module::transition_status::<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linked as i32 }>(
                module,
            );
        // Ensure that if the namespace binding was created it is not empty.
        if !is_undefined(Module::module_namespace(linked.arrow().arrow() as *const Module).base) {
            Module::get_module_namespace(
                isolate,
                Handle::<Module>::from_handle::<InState<Self, { ModuleStatus::Linked as i32 }>>(linked),
                ModuleImportPhase::Evaluation,
            );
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
        isolate: *mut Isolate,
        module: DirectHandle<InState<Self, { ModuleStatus::Linked as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // Module::evaluate returns the top-level capability of an already evaluated
        // or errored synthetic module.
        let evaluating = Module::transition_status_synthetic_module::<
            { ModuleStatus::Linked as i32 },
            { ModuleStatus::Evaluating as i32 },
        >(module);
        let evaluation_steps = function_cast(Foreign::foreign_address::<{ SYNTHETIC_MODULE_TAG }>(
            Self::evaluation_steps(evaluating.arrow().arrow().arrow() as *const Self).arrow(),
        ));
        // Deliberately received as a v8::Local<v8::Value>: the deprecated callback
        // signature only promises a Promise, it doesn't guarantee one.
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Promise>::to_local_2::<Value>(
            &rt::known(evaluation_steps)(
                rt::same_bytes(Utils::to_local::<NativeContext, Context>(Isolate::native_context(isolate))),
                rt::same_bytes(Utils::to_local_module(DirectHandle::<Module>::from_direct_handle_synthetic_module(
                    evaluating,
                ))),
            ),
            &raw mut result,
        ) {
            Module::record_error::<Self, { ModuleStatus::Evaluating as i32 }>(
                isolate,
                evaluating,
                direct_handle_tagged::<TaggedObject, Object>(Isolate::exception(isolate), isolate),
            );
            return MaybeDirectHandle::new();
        }
        let result_from_callback =
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const result) as *const Data);
        check!(is_js_promise(result_from_callback.deref_object()), c"IsJSPromise(*result_from_callback)");
        let capability = cast::<DirectHandle<Object>, DirectHandle<JSPromise>, JSPromise, Object>(result_from_callback);
        // The API contract is that the evaluation steps return a resolved promise on
        // success; the module's capability must settle with its status.
        let evaluated = Module::transition_status_synthetic_module::<
            { ModuleStatus::Evaluating as i32 },
            { ModuleStatus::Evaluated as i32 },
        >(evaluating);
        Module::set_top_level_capability(
            evaluated.arrow().arrow().arrow() as *mut Module,
            <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged::<JSPromise>(capability.deref()),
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
