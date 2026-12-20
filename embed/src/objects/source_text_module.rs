// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/source-text-module-inl.h, src/objects/source-text-module.cc, src/objects/source-text-module.h
// What libv8.so has in another form than src/objects/source_text_module.rs, or alone.

use super::*;

impl SourceTextModule {
    pub unsafe fn prepare_instantiate(
        isolate: *mut Isolate,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        context: Local<Context>,
        callbacks: *const UserResolveCallbacks,
    ) -> bool {
        // One of the callbacks must be set, otherwise we cannot resolve.
        // Obtain requested modules.
        let module_info = DirectHandle::<SourceTextModuleInfo>::with_object(
            Self::info(module.arrow().arrow().arrow() as *const Self),
            isolate,
        );
        let module_requests = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::module_requests(module_info.arrow().arrow().arrow()),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            Self::requested_modules(module.arrow().arrow().arrow() as *const Self),
            isolate,
        );
        let module_requests_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            module_requests.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..module_requests_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            let specifier = DirectHandle::<String>::with_object(
                ModuleRequest::specifier(module_request.arrow().arrow().arrow()),
                isolate,
            );
            let import_attributes = DirectHandle::<FixedArray>::with_object(
                ModuleRequest::import_attributes(module_request.arrow().arrow().arrow()),
                isolate,
            );
            match ModuleRequest::phase(module_request.arrow().arrow().arrow()) {
                ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                    let mut api_requested_module = Local::<v8_script::Module>::new();
                    if (*callbacks).module_callback().read_unaligned().is_some() {
                        if !MaybeLocal::<v8_script::Module>::to_local(
                            &rt::same_bytes::<_, MaybeLocal<v8_script::Module>>(rt::known(
                                (*callbacks).module_callback().read_unaligned(),
                            )(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::to_local_string(specifier)),
                                rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                                rt::same_bytes(Utils::to_local_module(
                                    DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(
                                        module,
                                    ),
                                )),
                            )),
                            &raw mut api_requested_module,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal::<v8_script::Module>::to_local(
                        &rt::same_bytes::<_, MaybeLocal<v8_script::Module>>(rt::known(
                            (*callbacks).module_callback_by_index().read_unaligned(),
                        )(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::to_local_module(
                                DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        )),
                        &raw mut api_requested_module,
                    ) {
                        return false;
                    }
                    let requested_module = Utils::open_direct_handle_module(Local::<v8_script::Module>::deref(
                        &raw const api_requested_module,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        requested_modules.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(requested_module.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                ModuleImportPhase::Source => {
                    let mut api_requested_module_source = Local::<v8_object::Object>::new();
                    if (*callbacks).source_callback().read_unaligned().is_some() {
                        if !MaybeLocal::<v8_object::Object>::to_local(
                            &rt::same_bytes::<_, MaybeLocal<v8_object::Object>>(rt::known(
                                (*callbacks).source_callback().read_unaligned(),
                            )(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::to_local_string(specifier)),
                                rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                                rt::same_bytes(Utils::to_local_module(
                                    DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(
                                        module,
                                    ),
                                )),
                            )),
                            &raw mut api_requested_module_source,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal::<v8_object::Object>::to_local(
                        &rt::same_bytes::<_, MaybeLocal<v8_object::Object>>(rt::known(
                            (*callbacks).source_callback_by_index().read_unaligned(),
                        )(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::to_local_module(
                                DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        )),
                        &raw mut api_requested_module_source,
                    ) {
                        return false;
                    }
                    let requested_module_source = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                        &raw const api_requested_module_source,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        requested_modules.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(requested_module_source.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
            }
        }
        // Recurse.
        let requested_modules_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle::<Module>::with_object(
                cast::<TaggedObject, Tagged<Module>, Module, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                isolate,
            );
            if !Module::prepare_instantiate(isolate, requested_module, context, callbacks) {
                return false;
            }
        }
        // Set up local exports.
        // TODO(neis): Create regular_exports array here instead of in factory method?
        let mut i: u32 = 0;
        let n = SourceTextModuleInfo::regular_export_count(module_info.arrow().arrow().arrow());
        while i < n {
            let cell_index =
                SourceTextModuleInfo::regular_export_cell_index(module_info.arrow().arrow().arrow(), i as i32);
            let export_names = DirectHandle::<FixedArray>::with_object(
                SourceTextModuleInfo::regular_export_export_names(module_info.arrow().arrow().arrow(), i as i32),
                isolate,
            );
            Self::create_export(isolate, module, cell_index, export_names);
            i += 1;
        }
        // Partially set up indirect exports.
        // For each indirect export, we create the appropriate slot in the export
        // table and store its SourceTextModuleInfoEntry there.  When we later find
        // the correct Cell in the module that actually provides the value, we replace
        // the SourceTextModuleInfoEntry by that Cell (see resolve_export).
        let special_exports = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::special_exports(module_info.arrow().arrow().arrow()),
            isolate,
        );
        let special_exports_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            special_exports.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::with_object(
                cast::<TaggedObject, Tagged<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        special_exports.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            let export_name = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    SourceTextModuleInfoEntry::export_name(entry.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            if is_undefined_object(export_name.deref_object()) {
                // Star export.
                continue;
            }
            Self::create_indirect_export(
                isolate,
                module,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(export_name),
                entry,
            );
        }
        true
    }
}
