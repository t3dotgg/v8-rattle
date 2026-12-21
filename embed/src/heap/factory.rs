// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h
// What libv8.so has in another form than src/heap/factory.rs, or alone.

use super::*;
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBase, ExternalStringResourceBaseVtable,
    ExternalStringResourceVtable,
};

impl Factory {
    /// Creates a new external String object.  There are two String encodings
    /// in the system: one-byte and two-byte.  Unlike other String types, it does
    /// not make sense to have a UTF-8 factory function for external strings,
    /// because we cannot change the underlying buffer.  Note that these strings
    /// are backed by a string resource that resides outside the V8 heap.
    pub unsafe fn new_external_string_from_one_byte(
        &self,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> MaybeHandle<String> {
        let length: usize = ((*resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).length)(resource.raw());
        if length > String::MAX_LENGTH as usize {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        let map = <DirectHandle<Map>>::from_handle(
            if ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).is_cacheable)(
                resource.raw() as *const ExternalStringResourceBase
            ) {
                self.external_one_byte_string_map()
            } else {
                self.uncached_external_one_byte_string_map()
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(self.isolate());
        let external_string = cast::<ExternalOneByteString, HeapObject, _, Tagged<ExternalOneByteString>>(
            self.make(map, AllocationType::Old),
        );
        external_string.init_pointer_table_fields(self.isolate());
        external_string.set_length(length as u32);
        external_string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        wrapper.set_resource(resource.cast());
        external_string.set_resource_wrapper(self.isolate(), wrapper);
        self.isolate().heap_mut().register_external_string(Tagged::from_tagged(external_string));
        MaybeHandle::from_handle(Handle_2::with_object(<Tagged<String>>::from_tagged(external_string), self.isolate()))
    }

    pub unsafe fn new_external_string_from_two_byte(
        &self,
        resource: Ptr<ExternalStringResource>,
    ) -> MaybeHandle<String> {
        let length: usize = ((*resource.cast::<Ptr<ExternalStringResourceVtable>>()).length)(resource.raw());
        if length > String::MAX_LENGTH as usize {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        let map = <DirectHandle<Map>>::from_handle(
            if ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).is_cacheable)(
                resource.raw() as *const ExternalStringResourceBase
            ) {
                self.external_two_byte_string_map()
            } else {
                self.uncached_external_two_byte_string_map()
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(self.isolate());
        let string = cast::<ExternalTwoByteString, HeapObject, _, Tagged<ExternalTwoByteString>>(
            self.make(map, AllocationType::Old),
        );
        string.init_pointer_table_fields(self.isolate());
        string.set_length(length as u32);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        wrapper.set_resource(resource.cast());
        string.set_resource_wrapper(self.isolate(), wrapper);
        self.isolate().heap_mut().register_external_string(Tagged::from_tagged(string));
        MaybeHandle::from_handle(Handle_2::with_object(string, self.isolate()))
    }
}

impl Factory {
    pub unsafe fn new_synthetic_module(
        &self,
        module_name: DirectHandle<String>,
        export_names: DirectHandle<FixedArray>,
        evaluation_steps: Option<unsafe extern "C" fn(u64, u64) -> u64>,
        host_defined_options: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<SyntheticModule> {
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let exports_len = *Ptr::to(&mut export_names.ulength()).value_move();
        let exports =
            <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                self.isolate(),
                exports_len,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let evaluation_steps_foreign = <DirectHandle<Foreign>>::from_handle(
            self.new_foreign::<{ SYNTHETIC_MODULE_TAG }>(rt::fn_address(evaluation_steps), AllocationType::Young),
        );
        let module = cast::<SyntheticModule, HeapObject, _, Tagged<SyntheticModule>>(
            self.make(DirectHandle::from_handle(self.synthetic_module_map()), AllocationType::Old),
        );
        module.set_hash(self.isolate().generate_identity_hash(Smi::MAX_VALUE as u32));
        module.set_module_namespace(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_deferred_module_namespace(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_status(ModuleStatus::Unlinked as i32);
        module.set_exception(
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_top_level_capability(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_name(module_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_export_names(export_names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_evaluation_steps(evaluation_steps_foreign.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_host_defined_options(host_defined_options.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        handle(module, self.isolate())
    }
}
