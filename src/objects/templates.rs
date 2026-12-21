// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/templates-inl.h, src/objects/templates.cc, src/objects/templates.h

use crate::instance_types;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{C_FUNCTION_TAG, KB, MB};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::Number;
use crate::include::v8_value::Value;
use crate::lib::algorithm::count_if_ptr___wrap_iter;
use crate::lib::atomic::{AtomicBaseFalse, AtomicFunctionTemplateInfoFlags, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::optional::optional_3;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4,
    BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, NewJSObjectType, RELAXED_LOAD, RELAXED_STORE,
    RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, StoreOrigin,
};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_js_object;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleUndefinedUnionAccessCheckInfo, DirectHandleUndefinedUnionFunctionTemplateInfo,
    DirectHandleUndefinedUnionInterceptorInfo, DirectHandleUndefinedUnionObjectTemplateInfo, Handle, Handle_2,
    direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::union;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseDictionaryShape, BaseNameDictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_table::{
    BaseShape, ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, MAX_CAPACITY,
    ObjectHashTableBase, ObjectHashTableShapeBase,
};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, eq, eq_tagged_impl, is_function_template_info, is_js_api_object, is_js_function,
    is_shared_function_info, is_string_heap_object,
};
use crate::src::objects::instance_type::{InstanceType, is_js_object_map};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined, is_undefined_object};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{NONE, PropertyCellType, PropertyConstness, PropertyDetails, Representation};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::Struct;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionSwissNameDictionary};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{Union, Union4};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::external_pointer::ExternalPointerMember_2;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::smi_hash32;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::Internals, src::objects::fixed_array::TaggedArrayBase};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionWithSignature {
    pub address: usize,
    pub signature: Ptr<CFunctionInfo>,
}

impl CFunctionWithSignature {
    #[inline]
    pub unsafe fn new(address: usize, signature: Ptr<CFunctionInfo>) -> Self { Self { address, signature } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfo {
    pub base: HeapObject,
    pub template_info_flags: SmiBitFieldMember<TemplateInfoFlags>,
}

rt::derives!(TemplateInfo, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfoFlags {
    pub base: BitFieldGroup<TemplateInfoFlags, u32>,
}

rt::derives!(TemplateInfoFlags, base: BitFieldGroup<TemplateInfoFlags, u32>);

impl TemplateInfoFlags {
    #[inline]
    pub unsafe fn is_cacheable(self) -> bool { self.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_cacheable(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn should_promote_to_read_only(self) -> bool {
        self.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_should_promote_to_read_only(self, value: bool) -> Self {
        self.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn serial_number(self) -> u32 {
        self.get::<u32, 2, 29, { BitField::<u32, 2, 29, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_2 }, 0>()
    }

    #[inline]
    pub unsafe fn with_serial_number(self, value: u32) -> Self {
        self.with::<u32, 2, 29, { BitField::<u32, 2, 29, u32>::MASK_U32 }, { BitField::<u32, 2, 29, u32>::MAX }, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
    }
}

/// Whether or not to cache every instance: when we materialize a getter or
/// setter from an lazy AccessorPair, we rely on this cache to be able to
/// always return the same getter or setter. However, objects will be cloned
/// anyways, so it's not observable if we didn't cache an instance.
/// Furthermore, a badly behaved embedder might create an unlimited number of
/// objects, so we limit the cache for those cases.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CachingMode {
    Limited,
    Unlimited,
}

impl TemplateInfo {
    pub const FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE: i32 = 1 * KB;

    /// While we could grow the cache until we run out of memory, we put
    /// a limit on it anyway to not crash for embedders that re-create templates
    /// instead of caching them.
    pub const MAX_TEMPLATE_INSTANTIATIONS_CACHE_SIZE: i32 = 1 * MB;

    /// Initial serial number value.
    pub const UNINITIALIZED_SERIAL_NUMBER: i32 = 0;

    /// Serial numbers less than this must not be reused.
    pub const FIRST_NON_UNIQUE_SERIAL_NUMBER: i32 = Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE;
}

impl TemplateInfoFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn probe_instantiations_cache_as<ReturnType: Copy>(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
    ) -> MaybeHandle<ReturnType> {
        cast::<ReturnType, Object, _, _>(Self::probe_instantiations_cache(isolate, native_context, info, caching_mode))
    }
}

rt::forward!(TemplateInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfoWithProperties {
    pub base: TemplateInfo,
    pub number_of_properties: TaggedMember<Smi>,
    pub property_list: TaggedMember<Union<ArrayList, Undefined>>,
    pub property_accessors: TaggedMember<Union<ArrayList, Undefined>>,
}

rt::derives!(TemplateInfoWithProperties, base: TemplateInfo);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateRareData {
    pub base: Struct,
    pub prototype_template: TaggedMember<Union<Undefined, ObjectTemplateInfo>>,
    pub prototype_provider_template: TaggedMember<Union<Undefined, FunctionTemplateInfo>>,
    pub parent_template: TaggedMember<Union<Undefined, FunctionTemplateInfo>>,
    pub named_property_handler: TaggedMember<Union<Undefined, InterceptorInfo>>,
    pub indexed_property_handler: TaggedMember<Union<Undefined, InterceptorInfo>>,
    pub instance_template: TaggedMember<Union<Undefined, ObjectTemplateInfo>>,
    pub instance_call_handler: TaggedMember<Union<Undefined, FunctionTemplateInfo>>,
    pub access_check_info: TaggedMember<Union<Undefined, AccessCheckInfo>>,
    pub c_function_overloads: TaggedMember<FixedArray>,
}

rt::derives!(FunctionTemplateRareData, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfo {
    pub base: TemplateInfoWithProperties,
    pub class_name: TaggedMember<Union<String, Undefined>>,
    pub interface_name: TaggedMember<Union<String, Undefined>>,
    pub signature: TaggedMember<Union<FunctionTemplateInfo, Undefined>>,
    pub rare_data: TaggedMember<Union<FunctionTemplateRareData, Undefined>>,
    pub shared_function_info: TaggedMember<Union<SharedFunctionInfo, Undefined>>,
    pub cached_property_name: TaggedMember<Object>,
    pub callback_data: TaggedMember<Object>,
    pub flag: AtomicFunctionTemplateInfoFlags,
    pub length: i16,
    pub instance_type: InstanceType,
    pub exception_context: u32,
    pub callback: ExternalPointerMember_2,
}

rt::derives!(FunctionTemplateInfo, base: TemplateInfoWithProperties);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfoFlags {
    pub base: BitFieldGroup<FunctionTemplateInfoFlags, u32>,
}

rt::derives!(FunctionTemplateInfoFlags, base: BitFieldGroup<FunctionTemplateInfoFlags, u32>);

impl FunctionTemplateInfoFlags {
    #[inline]
    pub unsafe fn published(self) -> bool { self.get::<bool, 7, 1, { <BitField<bool, 7, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_published(self, value: bool) -> Self {
        self.with::<bool, 7, 1, { <BitField<bool, 7, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_7 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(self) -> InstanceType {
        self.get::<InstanceType, 8, 12, { <BitField<InstanceType, 8, 12>>::MASK_INSTANCE_TYPE }, { BIT_FIELD_SHIFT_8 }, 0>()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_start(self, value: InstanceType) -> Self {
        self.with::<InstanceType, 8, 12, { <BitField<InstanceType, 8, 12>>::MASK_INSTANCE_TYPE }, 0, { BIT_FIELD_SHIFT_8 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(self) -> InstanceType {
        self.get::<InstanceType, 20, 12, { <BitField<InstanceType, 20, 12>>::MASK_INSTANCE_TYPE }, { BIT_FIELD_SHIFT_20 }, 0>()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_end(self, value: InstanceType) -> Self {
        self.with::<InstanceType, 20, 12, { <BitField<InstanceType, 20, 12>>::MASK_INSTANCE_TYPE }, 0, { BIT_FIELD_SHIFT_20 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn get_or_create_shared_function_info(
        isolate: Ptr<LocalIsolate>,
        info: DirectHandle<Self>,
        maybe_name: DirectHandle<Name>,
    ) -> Handle_2<SharedFunctionInfo> {
        // We don't support streaming compilation of scripts with natives, so we
        // don't need an off-thread implementation of this.
        unreachable!()
    }

    pub const NO_JS_API_OBJECT_TYPE: i32 = 0;
}

rt::forward!(FunctionTemplateInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfo {
    pub base: TemplateInfoWithProperties,
    pub constructor: TaggedMember<Union<FunctionTemplateInfo, Undefined>>,
    pub data: SmiBitFieldMember<ObjectTemplateInfoFlags>,
}

rt::derives!(ObjectTemplateInfo, base: TemplateInfoWithProperties);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfoFlags {
    pub base: BitFieldGroup<ObjectTemplateInfoFlags, u32>,
}

rt::derives!(ObjectTemplateInfoFlags, base: BitFieldGroup<ObjectTemplateInfoFlags, u32>);

impl ObjectTemplateInfoFlags {
    #[inline]
    pub unsafe fn is_immutable_prototype(self) -> bool {
        self.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_immutable_prototype(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_code_kind(self) -> bool { self.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_code_kind(self, value: bool) -> Self {
        self.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn embedder_field_count(self) -> i32 {
        self.get::<i32, 2, 28, { <BitField<i32, 2, 28>>::MASK_I32 }, { BIT_FIELD_SHIFT_2 }, 0>()
    }

    #[inline]
    pub unsafe fn with_embedder_field_count(self, value: i32) -> Self {
        self.with::<i32, 2, 28, { <BitField<i32, 2, 28>>::MASK_I32 }, { <BitField<i32, 2, 28>>::MAX }, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(ObjectTemplateInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateInfo {
    pub base: TemplateInfo,
    pub property_names: TaggedMember<FixedArray>,
}

rt::derives!(DictionaryTemplateInfo, base: TemplateInfo);

impl FunctionTemplateRareData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().function_template_rare_data_map());
        self.prototype_template.construct_from_read_only::<_, TaggedUnion<Union<Undefined, ObjectTemplateInfo>>>(
            witness.roots().undefined_value(),
        );
        self.prototype_provider_template
            .construct_from_read_only::<_, TaggedUnion<Union<Undefined, FunctionTemplateInfo>>>(
                witness.roots().undefined_value(),
            );
        self.parent_template.construct_from_read_only::<_, TaggedUnion<Union<Undefined, FunctionTemplateInfo>>>(
            witness.roots().undefined_value(),
        );
        self.named_property_handler.construct_from_read_only::<_, TaggedUnion<Union<Undefined, InterceptorInfo>>>(
            witness.roots().undefined_value(),
        );
        self.indexed_property_handler.construct_from_read_only::<_, TaggedUnion<Union<Undefined, InterceptorInfo>>>(
            witness.roots().undefined_value(),
        );
        self.instance_template.construct_from_read_only::<_, TaggedUnion<Union<Undefined, ObjectTemplateInfo>>>(
            witness.roots().undefined_value(),
        );
        self.instance_call_handler.construct_from_read_only::<_, TaggedUnion<Union<Undefined, FunctionTemplateInfo>>>(
            witness.roots().undefined_value(),
        );
        self.access_check_info.construct_from_read_only::<_, TaggedUnion<Union<Undefined, AccessCheckInfo>>>(
            witness.roots().undefined_value(),
        );
        self.c_function_overloads
            .construct_from_read_only::<_, Tagged<FixedArray>>(witness.roots().empty_fixed_array());
    }

    #[inline]
    pub unsafe fn prototype_template(&self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        self.prototype_template.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_template(
        &self,
        value: TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.prototype_template.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn prototype_provider_template(&self) -> TaggedUnion<Union<Undefined, FunctionTemplateInfo>> {
        self.prototype_provider_template.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_provider_template(
        &self,
        value: TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.prototype_provider_template.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn parent_template(&self) -> TaggedUnion<Union<Undefined, FunctionTemplateInfo>> {
        self.parent_template.load_2()
    }

    #[inline]
    pub unsafe fn set_parent_template(
        &self,
        value: TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.parent_template.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn named_property_handler(&self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        self.named_property_handler.load_2()
    }

    #[inline]
    pub unsafe fn set_named_property_handler(
        &self,
        value: TaggedUnion<Union<Undefined, InterceptorInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.named_property_handler.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn indexed_property_handler(&self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        self.indexed_property_handler.load_2()
    }

    #[inline]
    pub unsafe fn set_indexed_property_handler(
        &self,
        value: TaggedUnion<Union<Undefined, InterceptorInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.indexed_property_handler.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn instance_template(&self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        self.instance_template.load_2()
    }

    #[inline]
    pub unsafe fn set_instance_template(
        &self,
        value: TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.instance_template.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn instance_call_handler(&self) -> TaggedUnion<Union<Undefined, FunctionTemplateInfo>> {
        self.instance_call_handler.load_2()
    }

    #[inline]
    pub unsafe fn set_instance_call_handler(
        &self,
        value: TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.instance_call_handler.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn access_check_info(&self) -> TaggedUnion<Union<Undefined, AccessCheckInfo>> {
        self.access_check_info.load_2()
    }

    #[inline]
    pub unsafe fn set_access_check_info(
        &self,
        value: TaggedUnion<Union<Undefined, AccessCheckInfo>>,
        mode: WriteBarrierMode,
    ) {
        self.access_check_info.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn c_function_overloads(&self) -> Tagged<FixedArray> { self.c_function_overloads.load() }

    #[inline]
    pub unsafe fn set_c_function_overloads(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.c_function_overloads.store(self.base.base.p(), value, mode);
    }
}

impl FunctionTemplateInfo {
    // Begin flag bits ---------------------

    /// This FunctionTemplateInfo is just a storage for callback function and
    /// callback data for a callable ObjectTemplate object.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn is_object_template_call_handler(&self) -> bool {
        self.relaxed_flag().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_object_template_call_handler(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_side_effects(&self) -> bool {
        self.relaxed_flag().get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_side_effects(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn set_undetectable(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn undetectable(&self) -> bool {
        self.relaxed_flag().get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>()
    }

    /// If set, object instances created by this function requires access check.
    #[inline]
    pub unsafe fn needs_access_check(&self) -> bool {
        self.relaxed_flag().get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_needs_access_check(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn read_only_prototype(&self) -> bool {
        self.relaxed_flag().get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_read_only_prototype(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value),
        );
    }

    /// If set, do not create a prototype property for the associated
    /// JSFunction. This bit implies that neither the prototype_template nor the
    /// prototype_provider_template are instantiated.
    #[inline]
    pub unsafe fn remove_prototype(&self) -> bool {
        self.relaxed_flag().get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_remove_prototype(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value),
        );
    }

    /// If not set an access may be performed on calling the associated JSFunction.
    #[inline]
    pub unsafe fn accept_any_receiver(&self) -> bool {
        self.relaxed_flag().get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_accept_any_receiver(&self, value: bool) {
        self.set_relaxed_flag(
            self.relaxed_flag()
                .with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }, 0, 0>(value),
        );
    }

    /// This flag is used to check that the FunctionTemplateInfo instance is not
    /// changed after it became visible to TurboFan (either set in a
    /// SharedFunctionInfo or an accessor), because TF relies on immutability to
    /// safely read concurrently.
    #[inline]
    pub unsafe fn published(&self) -> bool { self.relaxed_flag().published() }

    /// This flag is used to check that the FunctionTemplateInfo instance is not
    /// changed after it became visible to TurboFan (either set in a
    /// SharedFunctionInfo or an accessor), because TF relies on immutability to
    /// safely read concurrently.
    #[inline]
    pub unsafe fn set_published(&self, value: bool) {
        rt::dcheck!(value);
        if self.published() {
            return;
        }
        check!(
            !HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())),
            c"!HeapLayout::InReadOnlySpace(this)"
        );
        self.set_relaxed_flag(self.relaxed_flag().with_published(value));
    }

    /// This specifies the permissible range of instance type of objects that can
    /// be allowed to be used as receivers with the given template.
    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(&self) -> InstanceType {
        self.relaxed_flag().allowed_receiver_instance_type_range_start()
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range_start(&self, value: InstanceType) {
        self.set_relaxed_flag(self.relaxed_flag().with_allowed_receiver_instance_type_range_start(value));
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(&self) -> InstanceType {
        self.relaxed_flag().allowed_receiver_instance_type_range_end()
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range_end(&self, value: InstanceType) {
        self.set_relaxed_flag(self.relaxed_flag().with_allowed_receiver_instance_type_range_end(value));
    }

    #[inline]
    pub unsafe fn flag(&self, tag: RelaxedLoadTag) -> FunctionTemplateInfoFlags {
        AtomicBaseFalse::<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>::load(
            &self.flag,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_flag(&self, value: FunctionTemplateInfoFlags, tag: RelaxedStoreTag) {
        AtomicBaseFalse::<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>::store(
            &self.flag,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// For ease of use of the BITFIELD macro.
    #[inline]
    pub unsafe fn relaxed_flag(&self) -> FunctionTemplateInfoFlags { self.flag(RELAXED_LOAD) }

    #[inline]
    pub unsafe fn set_relaxed_flag(&self, flags: FunctionTemplateInfoFlags) { self.set_flag(flags, RELAXED_STORE); }

    /// C function pointer that can be called from native code.
    #[inline]
    pub unsafe fn callback(&self, isolate: IsolateForSandbox) -> usize { self.callback.load(isolate) }

    #[inline]
    pub unsafe fn set_callback(&self, isolate: IsolateForSandbox, value: usize) { self.callback.store(isolate, value); }

    #[inline]
    pub unsafe fn init_callback(&self, isolate: IsolateForSandbox, value: usize) {
        self.callback.init(self.address(), isolate, value);
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(&self, isolate: IsolateForSandbox) {
        self.callback.remove_callback_redirection_for_serialization(isolate);
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(&self, isolate: IsolateForSandbox) {
        self.callback.restore_callback_redirection_after_deserialization(isolate);
    }

    #[inline]
    pub unsafe fn has_callback<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> bool {
        !is_the_hole_object(self.callback_data(ACQUIRE_LOAD))
    }

    #[inline]
    pub unsafe fn ensure_function_template_rare_data(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
    ) -> Tagged<FunctionTemplateRareData> {
        let extra = function_template_info.rare_data(ACQUIRE_LOAD).base;
        if is_undefined(extra) {
            Self::allocate_function_template_rare_data(isolate, function_template_info)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
        }
    }

    /// ObjectTemplateInfo or Undefined, used for the prototype property of the
    /// resulting JSFunction instance of this FunctionTemplate.
    #[inline]
    pub unsafe fn get_prototype_template(&self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, ObjectTemplateInfo>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
                .prototype_template()
        }
    }

    #[inline]
    pub unsafe fn set_prototype_template(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        prototype_template: DirectHandleUndefinedUnionObjectTemplateInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_prototype_template(prototype_template.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// In the case the prototype_template is Undefined we use the
    /// prototype_provider_template to retrieve the instance prototype. Either
    /// contains an FunctionTemplateInfo or Undefined.
    #[inline]
    pub unsafe fn get_prototype_provider_template(&self) -> TaggedUnion<Union<Undefined, Self>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, Self>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
                .prototype_provider_template()
        }
    }

    #[inline]
    pub unsafe fn set_prototype_provider_template(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        prototype_provider_template: DirectHandleUndefinedUnionFunctionTemplateInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_prototype_provider_template(
            prototype_provider_template.deref_2(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Used to create prototype chains. The parent_template's prototype is set as
    /// __proto__ of this FunctionTemplate's instance prototype. Is either a
    /// FunctionTemplateInfo or Undefined.
    #[inline]
    pub unsafe fn get_parent_template(&self) -> TaggedUnion<Union<Undefined, Self>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, Self>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra).parent_template()
        }
    }

    #[inline]
    pub unsafe fn set_parent_template(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        parent_template: DirectHandleUndefinedUnionFunctionTemplateInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_parent_template(parent_template.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Returns an InterceptorInfo or Undefined for named properties.
    #[inline]
    pub unsafe fn get_named_property_handler(&self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, InterceptorInfo>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
                .named_property_handler()
        }
    }

    #[inline]
    pub unsafe fn set_named_property_handler(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        named_property_handler: DirectHandleUndefinedUnionInterceptorInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_named_property_handler(named_property_handler.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Returns an InterceptorInfo or Undefined for indexed properties/elements.
    #[inline]
    pub unsafe fn get_indexed_property_handler(&self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, InterceptorInfo>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
                .indexed_property_handler()
        }
    }

    #[inline]
    pub unsafe fn set_indexed_property_handler(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        indexed_property_handler: DirectHandleUndefinedUnionInterceptorInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data
            .set_indexed_property_handler(indexed_property_handler.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// An ObjectTemplateInfo that is used when instantiating the JSFunction
    /// associated with this FunctionTemplateInfo. Contains either an
    /// ObjectTemplateInfo or Undefined. A default instance_template is assigned
    /// upon first instantiation if it's Undefined.
    #[inline]
    pub unsafe fn get_instance_template(&self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, ObjectTemplateInfo>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra).instance_template()
        }
    }

    #[inline]
    pub unsafe fn set_instance_template(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        instance_template: DirectHandleUndefinedUnionObjectTemplateInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_instance_template(instance_template.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Either a FunctionTemplateInfo or Undefined. If an instance_call_handler is
    /// provided the instances created from the associated JSFunction are marked as
    /// callable.
    #[inline]
    pub unsafe fn get_instance_call_handler(&self) -> TaggedUnion<Union<Undefined, Self>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, Self>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
                .instance_call_handler()
        }
    }

    #[inline]
    pub unsafe fn set_instance_call_handler(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        instance_call_handler: DirectHandleUndefinedUnionFunctionTemplateInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_instance_call_handler(instance_call_handler.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn get_access_check_info(&self) -> TaggedUnion<Union<Undefined, AccessCheckInfo>> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, AccessCheckInfo>>>::from_tagged(undefined)
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra).access_check_info()
        }
    }

    #[inline]
    pub unsafe fn set_access_check_info(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        access_check_info: DirectHandleUndefinedUnionAccessCheckInfo,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_access_check_info(access_check_info.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn get_c_function_overloads(&self) -> Tagged<FixedArray> {
        let extra = self.rare_data(ACQUIRE_LOAD).base;
        let undefined = Tagged::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            Tagged::from_tagged_read_only(get_read_only_roots().empty_fixed_array())
        } else {
            cast::<FunctionTemplateRareData, HeapObject, _, Tagged<FunctionTemplateRareData>>(extra)
                .c_function_overloads()
        }
    }

    #[inline]
    pub unsafe fn set_c_function_overloads(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
        c_function_overloads: DirectHandle<FixedArray>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        rare_data.set_c_function_overloads(c_function_overloads.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn set_instance_type(&self, api_instance_type: i32) {
        // Translate |api_instance_type| value from range
        // [Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
        //  Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE] to range
        // [Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType].
        rt::dcheck!(Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE <= api_instance_type);
        rt::dcheck!(api_instance_type <= Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE);
        // NO_JS_API_OBJECT_TYPE must correspond to JS_API_OBJECT_TYPE.
        const { assert!(Self::NO_JS_API_OBJECT_TYPE == 0) };
        const { assert!(instance_types::JS_API_OBJECT_TYPE as i32 == crate::instance_types::api::kFirstJSApiObjectType) };
        self.set_instance_type_instance_type(
            api_instance_type.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range(
        &self,
        api_instance_type_start: i32,
        api_instance_type_end: i32,
    ) {
        // Translate |api_instance_type_start| and |api_instance_type_end| values
        // from range [Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
        //             Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE] to range
        // [Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType].
        rt::dcheck!(Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE <= api_instance_type_start);
        rt::dcheck!(api_instance_type_start <= api_instance_type_end);
        rt::dcheck!(api_instance_type_end <= Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE);
        // NO_JS_API_OBJECT_TYPE must correspond to JS_API_OBJECT_TYPE.
        const { assert!(Self::NO_JS_API_OBJECT_TYPE == 0) };
        const { assert!(instance_types::JS_API_OBJECT_TYPE as i32 == crate::instance_types::api::kFirstJSApiObjectType) };
        self.set_allowed_receiver_instance_type_range_start(
            api_instance_type_start.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
        self.set_allowed_receiver_instance_type_range_end(
            api_instance_type_end.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
    }

    /// Returns parent function template or a null FunctionTemplateInfo.
    #[inline]
    pub unsafe fn get_parent(&self, isolate: Ptr<Isolate>) -> Tagged<Self> {
        let parent = TaggedObject::from_tagged_impl(self.get_parent_template().base.base);
        if is_undefined_object(parent) { <Tagged<Self>>::new() } else { cast::<Self, Object, _, Tagged<Self>>(parent) }
    }
}

impl ObjectTemplateInfo {
    /// Starting from given object template's constructor walk up the inheritance
    /// chain till a function template that has an instance template is found.
    #[inline]
    pub unsafe fn get_parent(&self, isolate: Ptr<Isolate>) -> Tagged<Self> {
        let maybe_ctor = TaggedObject::from_tagged_impl(self.constructor().base.base);
        if is_undefined_object(maybe_ctor) {
            return Tagged::new();
        }
        let mut constructor_val = cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(maybe_ctor);
        loop {
            constructor_val = constructor_val.get_parent(isolate);
            if constructor_val.base.is_null() {
                return Tagged::new();
            }
            let maybe_obj = TaggedObject::from_tagged_impl(constructor_val.get_instance_template().base.base);
            if !is_undefined_object(maybe_obj) {
                return cast::<Self, Object, _, _>(maybe_obj);
            }
        }
    }

    #[inline]
    pub unsafe fn embedder_field_count(&self) -> i32 { self.data().embedder_field_count() }

    #[inline]
    pub unsafe fn set_embedder_field_count(&self, count: i32) {
        // DCHECK_LE(count, JSObject::kMaxEmbedderFields);
        self.set_data(self.data().with_embedder_field_count(count));
    }

    #[inline]
    pub unsafe fn immutable_proto(&self) -> bool { self.data().is_immutable_prototype() }

    #[inline]
    pub unsafe fn set_immutable_proto(&self, immutable: bool) {
        self.set_data(self.data().with_is_immutable_prototype(immutable));
    }

    #[inline]
    pub unsafe fn code_like(&self) -> bool { self.data().is_code_kind() }

    #[inline]
    pub unsafe fn set_code_like(&self, is_code_like: bool) {
        self.set_data(self.data().with_is_code_kind(is_code_like));
    }
}

impl FunctionTemplateInfo {
    /// Returns true if |object| is an instance of this function template.
    #[inline]
    pub unsafe fn is_template_for(&self, object: Tagged<JSObject>) -> bool { self.is_template_for_map(object.map()) }
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn template_info_flags(&self) -> TemplateInfoFlags { self.template_info_flags.load() }

    #[inline]
    pub unsafe fn set_template_info_flags(&self, value: TemplateInfoFlags) { self.template_info_flags.store(value); }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { self.template_info_flags().is_cacheable() }

    #[inline]
    pub unsafe fn set_is_cacheable(&self, is_cacheable: bool) {
        self.set_template_info_flags(self.template_info_flags().with_is_cacheable(is_cacheable));
    }

    #[inline]
    pub unsafe fn should_promote_to_read_only(&self) -> bool {
        self.template_info_flags().should_promote_to_read_only()
    }

    #[inline]
    pub unsafe fn set_should_promote_to_read_only(&self, should_promote_to_read_only: bool) {
        rt::dcheck!(should_promote_to_read_only);
        self.set_template_info_flags(
            self.template_info_flags().with_should_promote_to_read_only(should_promote_to_read_only),
        );
    }

    #[inline]
    pub unsafe fn serial_number(&self) -> u32 { self.template_info_flags().serial_number() }

    #[inline]
    pub unsafe fn set_serial_number(&self, value: u32) {
        self.set_template_info_flags(self.template_info_flags().with_serial_number(value));
    }

    #[inline]
    pub unsafe fn get_hash(&self) -> u32 { smi_hash32(self.serial_number()) }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn class_name(&self) -> TaggedUnion<Union<String, Undefined>> { self.class_name.load_2() }

    #[inline]
    pub unsafe fn set_class_name(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.class_name.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn interface_name(&self) -> TaggedUnion<Union<String, Undefined>> { self.interface_name.load_2() }

    #[inline]
    pub unsafe fn set_interface_name(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.interface_name.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn signature(&self) -> TaggedUnion<Union<Self, Undefined>> { self.signature.load_2() }

    #[inline]
    pub unsafe fn set_signature(&self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        self.signature.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn rare_data(&self, tag: AcquireLoadTag) -> TaggedUnion<Union<FunctionTemplateRareData, Undefined>> {
        self.rare_data.acquire_load::<TaggedUnion<Union<FunctionTemplateRareData, Undefined>>>()
    }

    #[inline]
    pub unsafe fn set_rare_data(
        &self,
        value: TaggedUnion<Union<FunctionTemplateRareData, Undefined>>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.rare_data.release_store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn shared_function_info(&self) -> TaggedUnion<Union<SharedFunctionInfo, Undefined>> {
        self.shared_function_info.load_2()
    }

    #[inline]
    pub unsafe fn set_shared_function_info(
        &self,
        value: TaggedUnion<Union<SharedFunctionInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.shared_function_info.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn cached_property_name(&self) -> TaggedObject { self.cached_property_name.load_object() }

    #[inline]
    pub unsafe fn set_cached_property_name(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.cached_property_name.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn callback_data(&self, tag: AcquireLoadTag) -> TaggedObject {
        self.callback_data.acquire_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_callback_data(&self, value: TaggedObject, tag: ReleaseStoreTag, mode: WriteBarrierMode) {
        self.callback_data.release_store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn length(&self) -> i16 { self.length }

    #[inline]
    pub unsafe fn set_length(&self, value: i16) { self.m().length = value; }

    #[inline]
    pub unsafe fn instance_type(&self) -> InstanceType { self.instance_type }

    #[inline]
    pub unsafe fn set_instance_type_instance_type(&self, value: InstanceType) { self.m().instance_type = value; }

    #[inline]
    pub unsafe fn exception_context(&self) -> u32 { self.exception_context }

    #[inline]
    pub unsafe fn set_exception_context(&self, value: u32) { self.m().exception_context = value; }
}

impl ObjectTemplateInfo {
    #[inline]
    pub unsafe fn constructor(&self) -> TaggedUnion<Union<FunctionTemplateInfo, Undefined>> {
        self.constructor.load_2()
    }

    #[inline]
    pub unsafe fn set_constructor(
        &self,
        value: TaggedUnion<Union<FunctionTemplateInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.constructor.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn data(&self) -> ObjectTemplateInfoFlags { self.data.load() }

    #[inline]
    pub unsafe fn set_data(&self, value: ObjectTemplateInfoFlags) { self.data.store(value); }
}

impl DictionaryTemplateInfo {
    #[inline]
    pub unsafe fn property_names(&self) -> Tagged<FixedArray> { self.property_names.load() }

    #[inline]
    pub unsafe fn set_property_names(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.property_names.store(self.base.base.p(), value, mode);
    }
}

impl TemplateInfoWithProperties {
    #[inline]
    pub unsafe fn number_of_properties(&self) -> i32 { self.number_of_properties.load_smi().value() }

    #[inline]
    pub unsafe fn set_number_of_properties(&self, value: i32) {
        self.number_of_properties.store_smi(
            self.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn property_list(&self) -> TaggedUnion<Union<ArrayList, Undefined>> { self.property_list.load_2() }

    #[inline]
    pub unsafe fn set_property_list(&self, value: TaggedUnion<Union<ArrayList, Undefined>>, mode: WriteBarrierMode) {
        self.property_list.store_heap_object_ptr(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn property_accessors(&self) -> TaggedUnion<Union<ArrayList, Undefined>> {
        self.property_accessors.load_2()
    }

    #[inline]
    pub unsafe fn set_property_accessors(
        &self,
        value: TaggedUnion<Union<ArrayList, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.property_accessors.store_heap_object_ptr(self.base.base.p(), value, mode);
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn has_instance_type(&self) -> bool { self.instance_type() as i32 != Self::NO_JS_API_OBJECT_TYPE }

    pub unsafe fn get_or_create_shared_function_info_isolate(
        isolate: Ptr<Isolate>,
        info: DirectHandle<Self>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> Handle_2<SharedFunctionInfo> {
        let current_info = TaggedObject::from_tagged_impl(info.shared_function_info().base.base);
        if is_shared_function_info(current_info) {
            return handle(cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(current_info), isolate);
        }
        let mut name = <DirectHandle<Name>>::new();
        let name_string: DirectHandle<String> =
            if maybe_name.to_handle(name.p()) && is_string_heap_object(name.deref().base) {
                cast::<String, Name, _, DirectHandle<String>>(name)
            } else if is_string_heap_object(info.class_name().base) {
                direct_handle_tagged::<String, _, Handle_2<String>>(
                    cast::<String, Union<String, Undefined>, _, Tagged<String>>(info.class_name()),
                    isolate,
                )
            } else {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string())
            };
        let mut function_kind = FunctionKind::NormalFunction;
        if info.remove_prototype() {
            function_kind = FunctionKind::ConciseMethod;
        } else {
            function_kind = FunctionKind::NormalFunction;
        }
        let sfi = isolate.factory().new_shared_function_info_for_api_function(
            MaybeDirectHandle::from_direct_handle(name_string),
            info,
            function_kind,
        );
        // DCHECK(sfi->is_api_function());
        info.set_shared_function_info(TaggedUnion::from_tagged(sfi.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        sfi
    }

    pub unsafe fn is_template_for_map(&self, map: Tagged<Map>) -> bool {
        // There is a constraint on the object; check.
        if !is_js_object_map(map) {
            return false;
        }
        // Fetch the constructor function of the object.
        let cons_obj = map.get_constructor();
        let type_ = TaggedObject::new();
        if is_js_function(cons_obj) {
            let fun = cast::<JSFunction, Object, _, Tagged<JSFunction>>(cons_obj);
            if !fun.shared().is_api_function() {
                return false;
            }
            type_.assign(fun.shared().api_func_data().base.base);
        } else if is_function_template_info(cons_obj) {
            type_.assign(cast::<Self, Object, _, Tagged<Self>>(cons_obj).base.base);
        } else {
            return false;
        }
        rt::dcheck!(is_function_template_info(type_));
        // Iterate through the chain of inheriting function templates to
        // see if the required one occurs.
        while is_function_template_info(type_) {
            if eq_tagged_impl(type_.base, self.base.base.base.p()) {
                return true;
            }
            type_.assign(cast::<Self, Object, _, Tagged<Self>>(type_).get_parent_template().base.base);
        }
        // Didn't find the required type in the inheritance chain.
        false
    }

    /// Returns true if |object| is an API object and is constructed by this
    /// particular function template (skips walking up the chain of inheriting
    /// functions that is done by is_template_for).
    pub unsafe fn is_leaf_template_for_api_object(&self, object: TaggedObject) -> bool {
        if !is_js_api_object(object) {
            return false;
        }
        let mut result = false;
        let map = cast::<HeapObject, Object, _, TaggedHeapObject>(object).map();
        let constructor_obj = map.get_constructor();
        if is_js_function(constructor_obj) {
            let fun = cast::<JSFunction, Object, _, Tagged<JSFunction>>(constructor_obj);
            result = eq(self.base.base.base.p(), fun.shared().api_func_data().base.base);
        } else if is_function_template_info(constructor_obj) {
            result = eq(self.base.base.base.p(), constructor_obj.base);
        }
        rt::dcheck!(!result || self.is_template_for_map(map));
        result
    }

    pub unsafe fn seal_and_prepare_for_promotion_to_read_only(isolate: Ptr<Isolate>, info: DirectHandle<Self>) {
        if info.should_promote_to_read_only() {
            return;
        }
        check!(!HeapLayout::in_read_only_space(info.deref().base), c"!HeapLayout::InReadOnlySpace(*info)");
        info.ensure_has_serial_number(isolate);
        Self::get_or_create_shared_function_info_isolate(
            isolate,
            info,
            MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().empty_string()),
        );
        info.set_should_promote_to_read_only(true);
        info.set_published(true);
    }

    pub unsafe fn allocate_function_template_rare_data(
        isolate: Ptr<Isolate>,
        function_template_info: DirectHandle<Self>,
    ) -> Tagged<FunctionTemplateRareData> {
        // DCHECK(IsUndefined(function_template_info->rare_data(ACQUIRE_LOAD)));
        let rare_data = isolate.factory().new_function_template_rare_data::<Isolate>();
        function_template_info.set_rare_data(
            TaggedUnion::from_tagged(rare_data.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rare_data.deref()
    }

    /// Helper function for cached accessors.
    pub unsafe fn try_get_cached_property_name(
        isolate: Ptr<Isolate>,
        getter: TaggedObject,
    ) -> optional_3<Tagged<Name>> {
        if !is_function_template_info(getter) {
            if !is_js_function(getter) {
                return optional_3::new();
            }
            let info = cast::<JSFunction, Object, _, Tagged<JSFunction>>(getter).shared();
            if !info.is_api_function() {
                return optional_3::new();
            }
            getter.assign(info.api_func_data().base.base);
        }
        // Check if the accessor uses a cached property.
        let maybe_name = cast::<Self, Object, _, Tagged<Self>>(getter).cached_property_name();
        if is_the_hole_object(maybe_name) {
            return optional_3::new();
        }
        optional_3::from_value(cast::<Name, Object, _, Tagged<Name>>(maybe_name))
    }

    /// Fast API overloads.
    pub unsafe fn get_c_functions_count(&self) -> u32 {
        *Ptr::to(&mut cast::<FixedArray, FixedArray, _, Tagged<FixedArray>>(self.get_c_function_overloads()).ulength())
            .value_move()
    }

    pub unsafe fn get_c_function(&self, index: u32) -> CFunctionWithSignature {
        let c_function = Ptr::new(
            cast::<Foreign, Object, _, Tagged<Foreign>>(
                cast::<FixedArray, FixedArray, _, Tagged<FixedArray>>(self.get_c_function_overloads()).get(index),
            )
            .foreign_address::<{ C_FUNCTION_TAG }>() as *mut CFunction,
        );
        CFunctionWithSignature::new(c_function.get_address().raw() as usize, c_function.get_type_info())
    }
}

impl ObjectTemplateInfo {
    pub unsafe fn seal_and_prepare_for_promotion_to_read_only(isolate: Ptr<Isolate>, info: DirectHandle<Self>) {
        if info.should_promote_to_read_only() {
            return;
        }
        check!(!HeapLayout::in_read_only_space(info.deref().base), c"!HeapLayout::InReadOnlySpace(*info)");
        info.ensure_has_serial_number(isolate);
        info.set_should_promote_to_read_only(true);
    }
}

impl DictionaryTemplateInfo {
    pub unsafe fn create(isolate: Ptr<Isolate>, names: Ptr<span<string_view>>) -> DirectHandle<Self> {
        let property_names = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            names.size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut index: i32 = 0;
        let mut unused_array_index: u32 = 0;
        for name in rt::each(names.begin().__i, names.end().__i) {
            let internalized_name = <DirectHandle<String>>::from_handle_internalized_string(
                FactoryBase::<Factory>::internalize_string(&*isolate.factory(), *name),
            );
            // Check that property name cannot be used as index.
            check!(
                !internalized_name.as_array_index(unused_array_index.p()),
                c"!internalized_name->AsArrayIndex(&unused_array_index)"
            );
            property_names.set_value(
                index as u32,
                TaggedObject::from_tagged_impl(internalized_name.deref().base.base),
                DEFAULT_MODE,
            );
            index = index.wrapping_add(1);
        }
        isolate.factory().new_dictionary_template_info(property_names)
    }
}

pub unsafe fn create_slow_js_object_with_properties(
    isolate: Ptr<Isolate>,
    property_names: DirectHandle<FixedArray>,
    property_values: Ptr<span<MaybeLocal<Value>>>,
    num_properties_set: i32,
) -> DirectHandle<JSObject> {
    let object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_slow_js_object_from_map_with_capacity(
        DirectHandle::from_handle(isolate.slow_object_with_object_prototype_map()),
        num_properties_set,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mut properties = handle::<_, Handle_2<NameDictionary>>(
        cast::<
            NameDictionary,
            Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>,
            _,
            Tagged<NameDictionary>,
        >(object.raw_properties_or_hash()),
        isolate,
    );
    let mut i: i32 = 0;
    while i < property_values.size() as i32 {
        'next: {
            let mut property_value = Local::<Value>::new();
            if !property_values.index(i as usize).to_local(property_value.p()) {
                break 'next;
            }
            let name = <DirectHandle<String>>::with_object(
                cast::<String, Object, _, Tagged<String>>(property_names.get(i as u32)),
                isolate,
            );
            properties = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_handle::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
                { MAX_CAPACITY },
            >(
                isolate,
                properties,
                DirectHandle::from_direct_handle(name),
                Utils::open_direct_handle_data(property_value.deref().cast()),
                PropertyDetails::empty(PropertyCellType::NO_CELL),
                Ptr::null(),
            )
            .to_handle_checked();
            if name.is_interesting::<Isolate>(isolate) {
                properties.set_may_have_interesting_properties(true);
            }
        }
        i += 1;
    }
    object.set_raw_properties_or_hash(
        TaggedUnionSwissNameDictionary::from_tagged(properties.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    object
}

impl DictionaryTemplateInfo {
    pub unsafe fn new_instance(
        context: DirectHandle<NativeContext>,
        self_: DirectHandle<Self>,
        property_values: Ptr<span<MaybeLocal<Value>>>,
    ) -> DirectHandle<JSObject> {
        let isolate = Isolate::Current();
        let property_names = <DirectHandle<FixedArray>>::with_object(self_.property_names(), isolate);
        let property_names_len = *Ptr::to(&mut property_names.ulength()).value_move();
        let _cmp = property_names_len as usize == property_values.size();
        rt::check!(_cmp, v8_fatal, c"property_names_len == property_values.size()");
        let num_properties_set =
            count_if_ptr___wrap_iter(property_values.begin(), property_values.end(), NewInstanceClosure { _empty: 0 })
                as u32;
        if num_properties_set > JSObject::MAX_IN_OBJECT_PROPERTIES as u32 {
            return create_slow_js_object_with_properties(
                isolate,
                property_names,
                property_values,
                num_properties_set as i32,
            );
        }
        let can_use_map_cache = num_properties_set == property_names_len;
        let mut maybe_cached_map = MaybeDirectHandle::<Map>::new();
        if can_use_map_cache {
            maybe_cached_map =
                MaybeDirectHandle::from_maybe_handle(TemplateInfo::probe_instantiations_cache_as::<Map>(
                    isolate,
                    context,
                    <DirectHandle<TemplateInfo>>::from_direct_handle_dictionary_template_info(self_),
                    CachingMode::Unlimited,
                ));
        }
        let mut cached_map = <DirectHandle<Map>>::new();
        if can_use_map_cache && maybe_cached_map.to_handle(cached_map.p()) {
            // DCHECK(!cached_map->is_dictionary_map());
            let mut can_use_cached_map = !cached_map.is_deprecated();
            if can_use_cached_map {
                // Verify that the cached map can be reused.
                let descriptors = handle::<_, Handle_2<DescriptorArray>>(cached_map.instance_descriptors(), isolate);
                let mut i: i32 = 0;
                while i < property_values.size() as i32 {
                    let value = Utils::open_direct_handle_data(
                        property_values.index(i as usize).to_local_checked().deref().cast(),
                    );
                    let descriptor = InternalIndex::new(i as usize);
                    let details = descriptors.get_details(descriptor);
                    if !Object::fits_representation(value.deref_object(), details.representation(), true)
                        || !FieldType::now_contains(descriptors.get_field_type(descriptor), value)
                    {
                        can_use_cached_map = false;
                        break;
                    }
                    // Double representation means mutable heap number. In this case we need
                    // to allocate a new heap number to put in the dictionary.
                    if details.representation().equals(Representation::double()) {
                        // We allowed coercion in `fits_representation` above which means that
                        // we may deal with a Smi here.
                        *property_values.index(i as usize).m() = MaybeLocal::from_local_2(to_api_handle::<Number>(
                            DirectHandle::from_handle_heap_number(isolate.factory().new_heap_number_young(
                                Object::number_value(cast::<union::Number, Object, _, _>(value.deref_object())),
                            )),
                        ));
                    }
                    i += 1;
                }
                if can_use_cached_map {
                    // Create the object from the cached map.
                    check!(!cached_map.is_deprecated(), c"!cached_map->is_deprecated()");
                    let _cmp = cmp_eq_impl_lhs_js_object(context.object_function_prototype(), cached_map.prototype());
                    rt::check!(_cmp, v8_fatal, c"context->object_function_prototype() == cached_map->prototype()");
                    let object = isolate.factory().new_js_object_from_map(
                        cached_map,
                        AllocationType::Young,
                        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    );
                    let mut i: i32 = 0;
                    while i < property_values.size() as i32 {
                        let mut property_value = property_values.index(i as usize).to_local_checked();
                        let value = Utils::open_direct_handle_data(property_value.deref().cast());
                        let index = FieldIndex::for_property_index(cached_map.deref(), i, Representation::tagged());
                        object.fast_property_at_put(index, value.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
                        i += 1;
                    }
                    return DirectHandle::from_handle(object);
                }
            }
            // A cached map was either deprecated or the descriptors changed in
            // incompatible ways. We clear the cached map and continue with the generic
            // path.
            TemplateInfo::uncache_template_instantiation(
                isolate,
                context,
                <DirectHandle<TemplateInfo>>::from_direct_handle_dictionary_template_info(self_),
                CachingMode::Unlimited,
            );
        }
        // General case: We either don't have a cached map, or it is unusable for the
        // values provided.
        let mut current_map = <DirectHandle<Map>>::from_handle(
            isolate.factory().object_literal_map_from_cache(context, num_properties_set as i32),
        );
        let object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_from_map(
            current_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut current_property_index: i32 = 0;
        let mut i: i32 = 0;
        while i < property_values.size() as i32 {
            'next: {
                let mut property_value = Local::<Value>::new();
                if !property_values.index(i as usize).to_local(property_value.p()) {
                    break 'next;
                }
                let name = cast::<String, Object, _, Handle_2<String>>(handle::<_, Handle<Object>>(
                    property_names.get(i as u32),
                    isolate,
                ));
                let value = Utils::open_direct_handle_data(property_value.deref().cast());
                let attributes = NONE;
                let constness = PropertyConstness::Const;
                current_map = Map::transition_to_data_property(
                    isolate,
                    current_map,
                    DirectHandle::from_handle_string(name),
                    value,
                    attributes,
                    constness,
                    StoreOrigin::Named,
                );
                if current_map.is_dictionary_map() {
                    return create_slow_js_object_with_properties(
                        isolate,
                        property_names,
                        property_values,
                        num_properties_set as i32,
                    );
                }
                JSObject::migrate_to_map(isolate, object, current_map, 0);
                let details = current_map.get_last_descriptor_details();
                object.write_to_field(
                    InternalIndex::new(current_property_index as usize),
                    details,
                    value.deref_object(),
                );
                current_property_index = current_property_index.wrapping_add(1);
            }
            i += 1;
        }
        if can_use_map_cache {
            TemplateInfo::cache_template_instantiation(
                isolate,
                context,
                <DirectHandle<TemplateInfo>>::from_direct_handle_dictionary_template_info(self_),
                CachingMode::Unlimited,
                DirectHandle::from_direct_handle_map(direct_handle_tagged(object.map(), isolate)),
            );
        }
        object
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewInstanceClosure {
    pub _empty: u8,
}

impl NewInstanceClosure {
    #[inline]
    pub unsafe fn call(&self, maybe_value: MaybeLocal<Value>) -> bool { !maybe_value.is_empty() }
}

impl TemplateInfo {
    pub unsafe fn probe_instantiations_cache(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
    ) -> MaybeHandle<Object> {
        // DCHECK(info->is_cacheable());
        let serial_number = info.serial_number();
        if serial_number == Self::UNINITIALIZED_SERIAL_NUMBER as u32 {
            return MaybeHandle::new();
        }
        if serial_number < Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32 {
            let fast_cache = native_context.fast_template_instantiations_cache();
            let object = fast_cache.get(serial_number);
            if is_the_hole_object(object) {
                return MaybeHandle::new();
            }
            return MaybeHandle::from_handle_2(handle::<_, Handle<Object>>(object, isolate));
        }
        let cache = native_context.slow_template_instantiations_cache();
        let roots = ReadOnlyRoots::from_isolate(isolate);
        // Instead of detouring via Object::get_hash() load the hash directly.
        let hash = info.get_hash();
        let entry = cache.find_entry_read_only_roots::<DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase>(roots, DirectHandle::<Object, Handle<Object>>::from_direct_handle_template_info(info), hash as i32);
        if entry.is_found() {
            return MaybeHandle::from_handle_2(handle::<_, Handle<Object>>(cache.value_at(entry), isolate));
        }
        MaybeHandle::new()
    }

    pub unsafe fn cache_template_instantiation(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
        object: DirectHandle<Object, Handle<Object>>,
    ) {
        // DCHECK(info->is_cacheable());
        let serial_number = info.ensure_has_serial_number(isolate);
        if serial_number < Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32 {
            let fast_cache =
                handle::<_, Handle_2<FixedArray>>(native_context.fast_template_instantiations_cache(), isolate);
            fast_cache.set_value(serial_number, object.deref_object(), DEFAULT_MODE);
            return;
        }
        let cache =
            handle::<_, Handle_2<EphemeronHashTable>>(native_context.slow_template_instantiations_cache(), isolate);
        if matches!(caching_mode, CachingMode::Unlimited)
            || cache.number_of_elements() < Self::MAX_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32
        {
            // Instead of detouring via Object::get_hash() load the hash directly.
            let hash = info.get_hash();
            let new_cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put_with_hash(
                isolate,
                cache,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_template_info(info),
                object,
                hash as i32,
            );
            if new_cache.deref().base.base.ne(cache.deref().base.base) {
                native_context.set_slow_template_instantiations_cache(new_cache.deref());
            }
        }
    }

    pub unsafe fn uncache_template_instantiation(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
    ) {
        let serial_number = info.serial_number() as i32;
        if serial_number == Self::UNINITIALIZED_SERIAL_NUMBER {
            return;
        }
        if serial_number < Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE {
            let fast_cache = native_context.fast_template_instantiations_cache();
            rt::dcheck!(!is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                &fast_cache,
                serial_number as u32
            )));
            fast_cache.set_value(
                serial_number as u32,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            return;
        }
        let cache =
            handle::<_, Handle_2<EphemeronHashTable>>(native_context.slow_template_instantiations_cache(), isolate);
        // Instead of detouring via Object::get_hash() load the hash directly.
        let hash = info.get_hash();
        let mut was_present = false;
        let new_cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::remove_with_hash(
            isolate,
            cache,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_template_info(info),
            was_present.p(),
            hash as i32,
        );
        rt::dcheck!(was_present);
        if !new_cache.base.is_identical_to_handle_base(cache.base) {
            native_context.set_slow_template_instantiations_cache(new_cache.deref());
        }
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn break_at_entry(&self, isolate: Ptr<Isolate>) -> bool {
        let maybe_shared = TaggedObject::from_tagged_impl(self.shared_function_info().base.base);
        if is_shared_function_info(maybe_shared) {
            let shared = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(maybe_shared);
            return shared.break_at_entry(isolate);
        }
        false
    }
}

impl TemplateInfo {
    /// Initializes serial number if necessary and returns it.
    pub unsafe fn ensure_has_serial_number(&self, isolate: Ptr<Isolate>) -> u32 {
        let mut serial_number = self.serial_number();
        if serial_number == Self::UNINITIALIZED_SERIAL_NUMBER as u32 {
            check!(
                !HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.p().cast())),
                c"!HeapLayout::InReadOnlySpace(this)"
            );
            serial_number = isolate.heap_mut().get_next_template_serial_number();
            self.set_serial_number(serial_number);
        }
        serial_number
    }
}
