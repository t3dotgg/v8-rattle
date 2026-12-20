// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/access-info.cc, src/compiler/access-info.h
// What libv8.so has in another form than src/compiler/access_info.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_storage};

pub unsafe fn accessor_access_info_helper(
    ret: *mut PropertyAccessInfo,
    isolate: *mut Isolate,
    zone: *mut Zone,
    broker: *mut JSHeapBroker,
    ai_factory: *const AccessInfoFactory,
    receiver_map: MapRef,
    name: NameRef,
    holder_map: MapRef,
    holder: OptionalJSObjectRef,
    access_mode: AccessMode,
    get_accessors: *mut function_2<__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>>>,
) {
    let holder_instance_type = MapRef::instance_type(&raw const holder_map);
    if holder_instance_type == instance_types::JS_MODULE_NAMESPACE_TYPE
        || holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
    {
        let proto_info = DirectHandle::from_handle(JSHeapBroker::canonical_persistent_handle(
            broker,
            cast::<PrototypeInfo, Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>, _, Tagged<PrototypeInfo>>(
                Map::prototype_info(MapRef::object(&raw const holder_map).arrow().arrow()),
            ),
        ));
        let module_namespace = DirectHandle::from_handle(JSHeapBroker::canonical_persistent_handle(
            broker,
            cast::<JSModuleNamespace, Union<JSModuleNamespace, Undefined>, _, Tagged<JSModuleNamespace>>(
                PrototypeInfo::module_namespace(proto_info.arrow().arrow().arrow()),
            ),
        ));
        // A deferred module namespace triggers synchronous evaluation of its
        // module on the first non-symbol property access. We can only fold the
        // access into a direct cell load once that module is already evaluated;
        // before then, the load must go through the slow path that triggers
        // evaluation. The evaluated state is monotonic (a module never leaves
        // Evaluated), so this remains valid for the lifetime of the optimized
        // code without an extra compilation dependency.
        if holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            && !matches!(
                Module::status(JSModuleNamespace::module(module_namespace.arrow().arrow().arrow()).arrow()),
                ModuleStatus::Evaluated
            )
        {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let cell = JSHeapBroker::canonical_persistent_handle(
            broker,
            cast::<Cell, Object, _, Tagged<Cell>>(ObjectHashTableBase::lookup_with_hash(
                Module::exports(JSModuleNamespace::module(module_namespace.arrow().arrow().arrow()).arrow()).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_handle_name(NameRef::object(&raw const name)),
                Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(
                    NameRef::object(&raw const name).deref().base.base,
                ))),
            )),
        );
        if is_any_store(access_mode) {
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-set-p-v-receiver
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
            //
            // Storing to a module namespace object is always an error or a no-op in
            // JS.
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        if is_tdz_hole_object(Cell::value_with_relaxed_load_tag(cell.arrow().arrow(), RELAXED_LOAD)) {
            // This module has not been fully initialized yet.
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let cell_ref = try_make_ref_handle::<_, CellRef>(broker, cell, Flags::<u32, u32, u32>::new());
        if !cell_ref.has_value() {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        PropertyAccessInfo::module_export(ret, zone, receiver_map, cell_ref.value(), holder);
        return;
    }
    if matches!(access_mode, AccessMode::Has) {
        // Has is not supported for dictionary mode objects.
        // has_property checks don't call getter/setters, existence is sufficient.
        PropertyAccessInfo::fast_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalObjectRef::new(),
            OptionalJSObjectRef::new(),
        );
        return;
    }
    let maybe_accessors = DirectHandle::from_handle(function_2::call::<Handle<Object>>(get_accessors));
    if !is_accessor_pair(maybe_accessors.deref_object()) {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let accessors = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(maybe_accessors);
    let accessor = JSHeapBroker::canonical_persistent_handle_object(
        broker,
        if matches!(access_mode, AccessMode::Load) {
            AccessorPair::getter_with_acquire_load_tag(accessors.arrow().arrow().arrow(), ACQUIRE_LOAD)
        } else {
            AccessorPair::setter_with_acquire_load_tag(accessors.arrow().arrow().arrow(), ACQUIRE_LOAD)
        },
    );
    let accessor_ref = try_make_ref_handle_object(broker, accessor, Flags::<u32, u32, u32>::new());
    if !accessor_ref.has_value() {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let mut api_holder_ref = OptionalJSObjectRef::new();
    if !is_js_function(accessor.deref_object()) {
        rt::local!(
            CallOptimization,
            optimization =
                CallOptimization::construct::<LocalIsolate>(JSHeapBroker::local_isolate_or_isolate(broker), accessor)
        );
        if !CallOptimization::is_simple_api_call(optimization)
            || CallOptimization::is_cross_context_lazy_accessor_pair(
                optimization,
                NativeContextRef::object(&JSHeapBroker::target_native_context(broker)).deref(),
                MapRef::object(&raw const holder_map).deref(),
            )
        {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let mut holder_lookup = HolderLookup::HolderNotFound;
        let api_holder = JSHeapBroker::canonical_persistent_handle_handle::<_, Tagged<JSObject>>(
            broker,
            CallOptimization::lookup_holder_of_expected_type::<LocalIsolate>(
                optimization,
                JSHeapBroker::local_isolate_or_isolate(broker),
                DirectHandle::from_handle(MapRef::object(&raw const receiver_map)),
                &raw mut holder_lookup,
            ),
        );
        if matches!(holder_lookup, HolderLookup::HolderNotFound) {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        if !api_holder.base.is_null() {
            api_holder_ref = try_make_ref_handle::<_, JSObjectRef>(broker, api_holder, Flags::<u32, u32, u32>::new());
            if !api_holder_ref.has_value() {
                PropertyAccessInfo::invalid(ret, zone);
                return;
            }
        }
    }
    if matches!(access_mode, AccessMode::Load) {
        let mut cached_property_name =
            FunctionTemplateInfo::try_get_cached_property_name(isolate, accessor.deref_object());
        if cached_property_name.base.base.base.base.base.has_value() {
            let cached_property_name_ref = try_make_ref::<_, NameRef>(
                broker,
                *optional::value_mut(&raw mut cached_property_name),
                Flags::<u32, u32, u32>::new(),
            );
            if cached_property_name_ref.has_value() {
                AccessInfoFactory::compute_property_access_info(
                    ret,
                    ai_factory,
                    holder_map,
                    cached_property_name_ref.value(),
                    access_mode,
                    OptionalObjectRef::from_nullopt_t(NULLOPT),
                );
                if !PropertyAccessInfo::is_invalid(ret) {
                    return;
                }
            }
        }
    }
    if MapRef::is_dictionary_map(&raw const holder_map) {
        check!(!api_holder_ref.has_value(), c"!api_holder_ref.has_value()");
        PropertyAccessInfo::dictionary_proto_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            accessor_ref.value_object_ref(),
            api_holder_ref,
            name,
        );
    } else {
        PropertyAccessInfo::fast_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalObjectRef::from_ref_object_ref(accessor_ref.value_object_ref()),
            api_holder_ref,
        );
    }
}

impl AccessInfoFactory {
    pub unsafe fn compute_accessor_descriptor_access_info(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        holder_map: MapRef,
        holder: OptionalJSObjectRef,
        mut descriptor: InternalIndex,
        access_mode: AccessMode,
    ) {
        let mut descriptors = JSHeapBroker::canonical_persistent_handle(
            Self::broker(this),
            Map::instance_descriptors_with_acquire_load_tag(
                MapRef::object(&raw const holder_map).arrow().arrow(),
                ACQUIRE_LOAD,
            ),
        );
        let get_accessors = ComputeAccessorDescriptorAccessInfoClosure {
            this_: this,
            descriptors: &raw mut descriptors,
            descriptor: &raw mut descriptor,
        };
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>>>);
            accessor_access_info_helper(
                ret,
                Self::isolate(this),
                Self::zone(this),
                Self::broker(this),
                this,
                receiver_map,
                name,
                holder_map,
                holder,
                access_mode,
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>>>::construct(
                        t.p(),
                        get_accessors,
                    );
                    t.live()
                },
            );
        }
    }
}

impl AccessInfoFactory {
    pub unsafe fn compute_dictionary_proto_access_info(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        mut holder: JSObjectRef,
        mut dictionary_index: InternalIndex,
        access_mode: AccessMode,
        details: PropertyDetails,
    ) {
        check!(false, c"V8_DICT_PROPERTY_CONST_TRACKING_BOOL");
        // We can only inline accesses to constant properties.
        if !matches!(details.constness(), PropertyConstness::Const) {
            Self::invalid(ret, this);
            return;
        }
        if matches!(details.kind(), PropertyKind::Data) {
            PropertyAccessInfo::dictionary_proto_data_constant(
                ret,
                Self::zone(this),
                receiver_map,
                holder,
                dictionary_index,
                name,
            );
            return;
        }
        let get_accessors = ComputeDictionaryProtoAccessInfoClosure {
            this_: this,
            holder: &raw mut holder,
            dictionary_index: &raw mut dictionary_index,
        };
        {
            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>>>);
            accessor_access_info_helper(
                ret,
                Self::isolate(this),
                Self::zone(this),
                Self::broker(this),
                this,
                receiver_map,
                name,
                HeapObjectRef::map(&raw const holder.base.base, Self::broker(this)),
                OptionalJSObjectRef::from_ref_js_object_ref(holder),
                access_mode,
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>>>::construct(
                        t.p(),
                        get_accessors,
                    );
                    t.live()
                },
            );
        }
    }
}
