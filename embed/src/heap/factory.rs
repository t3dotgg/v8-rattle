// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h
// What libv8.so has in another form than src/heap/factory.rs, or alone.

use super::*;
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};

impl Factory {
    /// Creates a new external String object.  There are two String encodings
    /// in the system: one-byte and two-byte.  Unlike other String types, it does
    /// not make sense to have a UTF-8 factory function for external strings,
    /// because we cannot change the underlying buffer.  Note that these strings
    /// are backed by a string resource that resides outside the V8 heap.
    pub unsafe fn new_external_string_from_one_byte(
        this: *mut Self,
        resource: *mut ExternalOneByteStringResource,
    ) -> MaybeHandle<String> {
        let length: usize = ((**(resource as *const *const ExternalOneByteStringResourceVtable)).length)(resource);
        if length > String::MAX_LENGTH as usize {
            throw_new_error_2!(Self::isolate(this), new_invalid_string_length_error());
        }
        if length == 0 {
            return MaybeHandle::from_handle(FactoryBase::<Self>::empty_string(this as *mut FactoryBase<Self>));
        }
        let map = DirectHandle::<Map>::from_handle(
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                FactoryBase::external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::uncached_external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(Self::isolate(this));
        let external_string = cast::<ExternalOneByteString, HeapObject, _, Tagged<ExternalOneByteString>>(Self::make(
            this,
            map,
            AllocationType::Old,
        ));
        ExternalString::init_pointer_table_fields(external_string.arrow() as *mut ExternalString, Self::isolate(this));
        String::set_length(external_string.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(external_string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(
            external_string.arrow() as *mut ExternalString,
            Self::isolate(this),
            wrapper,
        );
        Heap::register_external_string(Isolate::heap_mut(Self::isolate(this)), Tagged::from_tagged(external_string));
        MaybeHandle::from_handle(Handle::with_object(
            <Tagged<String>>::from_tagged(external_string),
            Self::isolate(this),
        ))
    }

    pub unsafe fn new_external_string_from_two_byte(
        this: *mut Self,
        resource: *mut ExternalStringResource,
    ) -> MaybeHandle<String> {
        let length: usize = ((**(resource as *const *const ExternalStringResourceVtable)).length)(resource);
        if length > String::MAX_LENGTH as usize {
            throw_new_error_2!(Self::isolate(this), new_invalid_string_length_error());
        }
        if length == 0 {
            return MaybeHandle::from_handle(FactoryBase::<Self>::empty_string(this as *mut FactoryBase<Self>));
        }
        let map = DirectHandle::<Map>::from_handle(
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                FactoryBase::external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::uncached_external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(Self::isolate(this));
        let string = cast::<ExternalTwoByteString, HeapObject, _, Tagged<ExternalTwoByteString>>(Self::make(
            this,
            map,
            AllocationType::Old,
        ));
        ExternalString::init_pointer_table_fields(string.arrow() as *mut ExternalString, Self::isolate(this));
        String::set_length(string.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(string.arrow() as *mut ExternalString, Self::isolate(this), wrapper);
        Heap::register_external_string(Isolate::heap_mut(Self::isolate(this)), Tagged::from_tagged(string));
        MaybeHandle::from_handle(Handle::with_object(string, Self::isolate(this)))
    }
}

impl Factory {
    pub unsafe fn new_synthetic_module(
        this: *mut Self,
        module_name: DirectHandle<String>,
        export_names: DirectHandle<FixedArray>,
        evaluation_steps: Option<unsafe extern "C" fn(usize, usize) -> usize>,
        host_defined_options: DirectHandle<Object>,
    ) -> Handle<SyntheticModule> {
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let exports_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            export_names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let exports = DirectHandle::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
            Self::isolate(this),
            exports_len,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let evaluation_steps_foreign = DirectHandle::from_handle(Self::new_foreign::<{ SYNTHETIC_MODULE_TAG }>(
            this,
            rt::fn_address(evaluation_steps),
            AllocationType::Young,
        ));
        let module = cast::<SyntheticModule, HeapObject, _, Tagged<SyntheticModule>>(Self::make(
            this,
            DirectHandle::from_handle(FactoryBase::synthetic_module_map::<Isolate>(this as *mut FactoryBase<Self>)),
            AllocationType::Old,
        ));
        Module::set_hash(
            module.arrow() as *mut Module,
            Isolate::generate_identity_hash(Self::isolate(this), Smi::MAX_VALUE as u32),
        );
        Module::set_module_namespace(
            module.arrow() as *mut Module,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.arrow() as *mut Module,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_status(module.arrow() as *mut Module, ModuleStatus::Unlinked as i32);
        Module::set_exception(
            module.arrow() as *mut Module,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.arrow() as *mut Module,
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SyntheticModule::set_name(module.arrow(), module_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SyntheticModule::set_export_names(module.arrow(), export_names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Module::set_exports(module.arrow() as *mut Module, exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SyntheticModule::set_evaluation_steps(
            module.arrow(),
            evaluation_steps_foreign.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SyntheticModule::set_host_defined_options(
            module.arrow(),
            host_defined_options.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handle::<SyntheticModule, Tagged<SyntheticModule>>(module, Self::isolate(this))
    }
}
