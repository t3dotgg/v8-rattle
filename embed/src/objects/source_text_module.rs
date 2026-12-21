// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/source-text-module-inl.h, src/objects/source-text-module.cc, src/objects/source-text-module.h
// What libv8.so has in another form than src/objects/source_text_module.rs, or alone.

use super::*;
use crate::include::v8_local_handle::MaybeLocal;

impl SourceTextModule {
    pub unsafe fn prepare_instantiate(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        context: Local<Context>,
        callbacks: Ptr<UserResolveCallbacks>,
    ) -> bool {
        // One of the callbacks must be set, otherwise we cannot resolve.
        // Obtain requested modules.
        let module_info = <DirectHandle<SourceTextModuleInfo>>::with_object(module.info(), isolate);
        let module_requests = <DirectHandle<FixedArray>>::with_object(module_info.module_requests(), isolate);
        let requested_modules = <DirectHandle<FixedArray>>::with_object(module.requested_modules(), isolate);
        let module_requests_len = *Ptr::to(&mut module_requests.ulength()).value_move();
        for i in 0..module_requests_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                isolate,
            );
            let specifier = <DirectHandle<String>>::with_object(module_request.specifier(), isolate);
            let import_attributes =
                <DirectHandle<FixedArray>>::with_object(module_request.import_attributes(), isolate);
            match module_request.phase() {
                ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                    let mut api_requested_module = Local::<v8_script::Module>::new();
                    if callbacks.module_callback().read_unaligned().is_some() {
                        if !rt::same_bytes::<_, MaybeLocal<v8_script::Module>>(rt::known(
                            callbacks.module_callback().read_unaligned(),
                        )(
                            rt::same_bytes(context),
                            rt::same_bytes(Utils::to_local_string(specifier)),
                            rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                            rt::same_bytes(Utils::to_local_module(
                                <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        ))
                        .to_local(api_requested_module.p())
                        {
                            return false;
                        }
                    } else if !rt::same_bytes::<_, MaybeLocal<v8_script::Module>>(rt::known(
                        callbacks.module_callback_by_index().read_unaligned(),
                    )(
                        rt::same_bytes(context),
                        i as usize,
                        rt::same_bytes(Utils::to_local_module(
                            <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                        )),
                    ))
                    .to_local(api_requested_module.p())
                    {
                        return false;
                    }
                    let requested_module = Utils::open_direct_handle_module(api_requested_module.deref());
                    requested_modules.set_value(
                        i,
                        TaggedObject::from_tagged_impl(requested_module.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                ModuleImportPhase::Source => {
                    let mut api_requested_module_source = Local::<v8_object::Object>::new();
                    if callbacks.source_callback().read_unaligned().is_some() {
                        if !rt::same_bytes::<_, MaybeLocal<v8_object::Object>>(rt::known(
                            callbacks.source_callback().read_unaligned(),
                        )(
                            rt::same_bytes(context),
                            rt::same_bytes(Utils::to_local_string(specifier)),
                            rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                            rt::same_bytes(Utils::to_local_module(
                                <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        ))
                        .to_local(api_requested_module_source.p())
                        {
                            return false;
                        }
                    } else if !rt::same_bytes::<_, MaybeLocal<v8_object::Object>>(rt::known(
                        callbacks.source_callback_by_index().read_unaligned(),
                    )(
                        rt::same_bytes(context),
                        i as usize,
                        rt::same_bytes(Utils::to_local_module(
                            <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                        )),
                    ))
                    .to_local(api_requested_module_source.p())
                    {
                        return false;
                    }
                    let requested_module_source = Utils::open_direct_handle_object(api_requested_module_source.deref());
                    requested_modules.set_value(
                        i,
                        TaggedObject::from_tagged_impl(requested_module_source.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
            }
        }
        // Recurse.
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                isolate,
            );
            if matches!(module_request.phase(), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module =
                Handle_2::with_object(cast::<Module, Object, _, Tagged<Module>>(requested_modules.get(i)), isolate);
            if !Module::prepare_instantiate(isolate, requested_module, context, callbacks) {
                return false;
            }
        }
        // Set up local exports.
        // TODO(neis): Create regular_exports array here instead of in factory method?
        let mut i: u32 = 0;
        let n = module_info.regular_export_count();
        while i < n {
            let cell_index = module_info.regular_export_cell_index(i as i32);
            let export_names =
                <DirectHandle<FixedArray>>::with_object(module_info.regular_export_export_names(i as i32), isolate);
            Self::create_export(isolate, module, cell_index, export_names);
            i += 1;
        }
        // Partially set up indirect exports.
        // For each indirect export, we create the appropriate slot in the export
        // table and store its SourceTextModuleInfoEntry there.  When we later find
        // the correct Cell in the module that actually provides the value, we replace
        // the SourceTextModuleInfoEntry by that Cell (see resolve_export).
        let special_exports = <DirectHandle<FixedArray>>::with_object(module_info.special_exports(), isolate);
        let special_exports_len = *Ptr::to(&mut special_exports.ulength()).value_move();
        for i in 0..special_exports_len {
            let entry = <DirectHandle<SourceTextModuleInfoEntry>>::with_object(
                cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(special_exports.get(i)),
                isolate,
            );
            let export_name = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(entry.export_name().base.base),
                isolate,
            );
            if is_undefined_object(export_name.deref_object()) {
                // Star export.
                continue;
            }
            Self::create_indirect_export(isolate, module, cast::<String, Object, _, _>(export_name), entry);
        }
        true
    }
}
