// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/templates-inl.h, src/objects/templates.cc, src/objects/templates.h

use crate::instance_types;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{C_FUNCTION_TAG, KB, MB};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::Number;
use crate::include::v8_value::Value;
use crate::lib::algorithm::count_if;
use crate::lib::atomic::{AtomicFunctionTemplateInfoFlags, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::api::api_natives::GetParent;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_20, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4,
    BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, NewJSObjectType, RELAXED_LOAD, RELAXED_STORE,
    RELEASE_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, StoreOrigin,
};
use crate::src::copies::base::logging::{cmp_eq_impl_js_object, cmp_eq_impl_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{Construct, FactoryBase};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::union;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseDictionaryShape, BaseNameDictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_table::{
    BaseShape, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase,
    ObjectHashTableShapeBase,
};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, eq, eq_tagged_impl, is_function_template_info, is_js_api_object, is_js_function,
    is_shared_function_info, is_string_heap_object,
};
use crate::src::objects::instance_type::{InstanceType, is_js_object_map};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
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
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_generator::GetOrCreateSharedFunctionInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionWithSignature {
    pub address: usize,
    pub signature: *const CFunctionInfo,
}

impl CFunctionWithSignature {
    #[inline]
    pub unsafe fn new(address: usize, signature: *const CFunctionInfo) -> Self { Self { address, signature } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfo {
    pub base: HeapObject,
    pub template_info_flags: SmiBitFieldMember<TemplateInfoFlags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfoFlags {
    pub base: BitFieldGroup<TemplateInfoFlags, u32>,
}

impl TemplateInfoFlags {
    #[inline]
    pub unsafe fn is_cacheable(self) -> bool {
        self.base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_cacheable(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn should_promote_to_read_only(self) -> bool {
        self.base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_should_promote_to_read_only(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn serial_number(self) -> u32 {
        self.base.get::<u32, 2, 29, { BitField::<u32, 2, 29, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_2 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_serial_number(self, value: u32) -> Self {
        self.base.with_u32::<2, 29, { BitField::<u32, 2, 29, u32>::MASK_U32 }, { BitField::<u32, 2, 29, u32>::MAX }, { BIT_FIELD_SHIFT_2 }>(value)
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
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn probe_instantiations_cache_as<ReturnType: Copy>(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
    ) -> MaybeHandle<ReturnType> {
        cast::<MaybeHandle<Object>, MaybeHandle<ReturnType>, ReturnType, Object>(Self::probe_instantiations_cache(
            isolate,
            native_context,
            info,
            caching_mode,
        ))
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfoFlags {
    pub base: BitFieldGroup<FunctionTemplateInfoFlags, u32>,
}

impl FunctionTemplateInfoFlags {
    #[inline]
    pub unsafe fn published(self) -> bool {
        self.base.get::<bool, 7, 1, { <BitField<bool, 7, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_published(self, value: bool) -> Self {
        self.base.with::<bool, 7, 1, { <BitField<bool, 7, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_7 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(self) -> InstanceType {
        self.base.get::<InstanceType, 8, 12, { <BitField<InstanceType, 8, 12>>::MASK_INSTANCE_TYPE }, { BIT_FIELD_SHIFT_8 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_start(self, value: InstanceType) -> Self {
        self.base
            .with_instance_type::<8, { <BitField<InstanceType, 8, 12>>::MASK_INSTANCE_TYPE }, { BIT_FIELD_SHIFT_8 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(self) -> InstanceType {
        self.base.get::<InstanceType, 20, 12, { <BitField<InstanceType, 20, 12>>::MASK_INSTANCE_TYPE }, { BIT_FIELD_SHIFT_20 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_end(self, value: InstanceType) -> Self {
        self.base
            .with_instance_type::<20, { <BitField<InstanceType, 20, 12>>::MASK_INSTANCE_TYPE }, { BIT_FIELD_SHIFT_20 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn get_or_create_shared_function_info(
        isolate: *mut LocalIsolate,
        info: DirectHandle<Self>,
        maybe_name: DirectHandle<Name>,
    ) -> Handle<SharedFunctionInfo> {
        // We don't support streaming compilation of scripts with natives, so we
        // don't need an off-thread implementation of this.
        unreachable!()
    }

    pub const NO_JS_API_OBJECT_TYPE: i32 = 0;
}

rt::forward!(FunctionTemplateInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(FunctionTemplateInfo as GetOrCreateSharedFunctionInfo<LocalIsolate, DirectHandle<Name>>: get_or_create_shared_function_info(isolate: *mut LocalIsolate, info: DirectHandle<FunctionTemplateInfo>, maybe_name: DirectHandle<Name>) -> Handle<SharedFunctionInfo> = Self::get_or_create_shared_function_info);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfo {
    pub base: TemplateInfoWithProperties,
    pub constructor: TaggedMember<Union<FunctionTemplateInfo, Undefined>>,
    pub data: SmiBitFieldMember<ObjectTemplateInfoFlags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfoFlags {
    pub base: BitFieldGroup<ObjectTemplateInfoFlags, u32>,
}

impl ObjectTemplateInfoFlags {
    #[inline]
    pub unsafe fn is_immutable_prototype(self) -> bool {
        self.base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_immutable_prototype(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_code_kind(self) -> bool {
        self.base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_code_kind(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn embedder_field_count(self) -> i32 {
        self.base.get::<i32, 2, 28, { <BitField<i32, 2, 28>>::MASK_I32 }, { BIT_FIELD_SHIFT_2 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_embedder_field_count(self, value: i32) -> Self {
        self.base.with_i32::<2, 28, { <BitField<i32, 2, 28>>::MASK_I32 }, { <BitField<i32, 2, 28>>::MAX }, { BIT_FIELD_SHIFT_2 }>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

rt::forward!(ObjectTemplateInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateInfo {
    pub base: TemplateInfo,
    pub property_names: TaggedMember<FixedArray>,
}

impl FunctionTemplateRareData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).function_template_rare_data_map());
        <TaggedMember<Union<Undefined, ObjectTemplateInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
        >(&raw mut (*this).prototype_template, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, FunctionTemplateInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        >(&raw mut (*this).prototype_provider_template, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, FunctionTemplateInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        >(&raw mut (*this).parent_template, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, InterceptorInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, InterceptorInfo>>,
        >(&raw mut (*this).named_property_handler, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, InterceptorInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, InterceptorInfo>>,
        >(&raw mut (*this).indexed_property_handler, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, ObjectTemplateInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
        >(&raw mut (*this).instance_template, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, FunctionTemplateInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        >(&raw mut (*this).instance_call_handler, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<Undefined, AccessCheckInfo>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<Undefined, AccessCheckInfo>>,
        >(&raw mut (*this).access_check_info, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<FixedArray>>::construct_from_read_only::<FixedArray, Tagged<FixedArray>>(
            &raw mut (*this).c_function_overloads,
            AllocationWitness::roots(witness).empty_fixed_array(),
        );
    }
}

rt::forward!(FunctionTemplateRareData as Construct: construct(this: *mut Self, witness: *const AllocationWitness) = Self::construct);

impl FunctionTemplateRareData {
    #[inline]
    pub unsafe fn prototype_template(this: *const Self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        (*this).prototype_template.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_template(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, ObjectTemplateInfo>>>::store_heap_object_ptr(
            &raw mut (*this).prototype_template,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_provider_template(
        this: *const Self,
    ) -> TaggedUnion<Union<Undefined, FunctionTemplateInfo>> {
        (*this).prototype_provider_template.load_2()
    }

    #[inline]
    pub unsafe fn set_prototype_provider_template(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, FunctionTemplateInfo>>>::store_heap_object_ptr(
            &raw mut (*this).prototype_provider_template,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn parent_template(this: *const Self) -> TaggedUnion<Union<Undefined, FunctionTemplateInfo>> {
        (*this).parent_template.load_2()
    }

    #[inline]
    pub unsafe fn set_parent_template(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, FunctionTemplateInfo>>>::store_heap_object_ptr(
            &raw mut (*this).parent_template,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn named_property_handler(this: *const Self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        (*this).named_property_handler.load_2()
    }

    #[inline]
    pub unsafe fn set_named_property_handler(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, InterceptorInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, InterceptorInfo>>>::store_heap_object_ptr(
            &raw mut (*this).named_property_handler,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_property_handler(this: *const Self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        (*this).indexed_property_handler.load_2()
    }

    #[inline]
    pub unsafe fn set_indexed_property_handler(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, InterceptorInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, InterceptorInfo>>>::store_heap_object_ptr(
            &raw mut (*this).indexed_property_handler,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_template(this: *const Self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        (*this).instance_template.load_2()
    }

    #[inline]
    pub unsafe fn set_instance_template(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, ObjectTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, ObjectTemplateInfo>>>::store_heap_object_ptr(
            &raw mut (*this).instance_template,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_call_handler(this: *const Self) -> TaggedUnion<Union<Undefined, FunctionTemplateInfo>> {
        (*this).instance_call_handler.load_2()
    }

    #[inline]
    pub unsafe fn set_instance_call_handler(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, FunctionTemplateInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, FunctionTemplateInfo>>>::store_heap_object_ptr(
            &raw mut (*this).instance_call_handler,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn access_check_info(this: *const Self) -> TaggedUnion<Union<Undefined, AccessCheckInfo>> {
        (*this).access_check_info.load_2()
    }

    #[inline]
    pub unsafe fn set_access_check_info(
        this: *mut Self,
        value: TaggedUnion<Union<Undefined, AccessCheckInfo>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Undefined, AccessCheckInfo>>>::store_heap_object_ptr(
            &raw mut (*this).access_check_info,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn c_function_overloads(this: *const Self) -> Tagged<FixedArray> { (*this).c_function_overloads.load() }

    #[inline]
    pub unsafe fn set_c_function_overloads(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(
            &raw mut (*this).c_function_overloads,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl FunctionTemplateInfo {
    // Begin flag bits ---------------------

    /// This FunctionTemplateInfo is just a storage for callback function and
    /// callback data for a callable ObjectTemplate object.
    #[inline]
    pub unsafe fn is_object_template_call_handler(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_object_template_call_handler(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_side_effects(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_side_effects(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn set_undetectable(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn undetectable(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    /// If set, object instances created by this function requires access check.
    #[inline]
    pub unsafe fn needs_access_check(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_needs_access_check(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn read_only_prototype(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_read_only_prototype(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value),
        );
    }

    /// If set, do not create a prototype property for the associated
    /// JSFunction. This bit implies that neither the prototype_template nor the
    /// prototype_provider_template are instantiated.
    #[inline]
    pub unsafe fn remove_prototype(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_remove_prototype(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value),
        );
    }

    /// If not set an access may be performed on calling the associated JSFunction.
    #[inline]
    pub unsafe fn accept_any_receiver(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_accept_any_receiver(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0, 0, 0>(value),
        );
    }

    /// This flag is used to check that the FunctionTemplateInfo instance is not
    /// changed after it became visible to TurboFan (either set in a
    /// SharedFunctionInfo or an accessor), because TF relies on immutability to
    /// safely read concurrently.
    #[inline]
    pub unsafe fn published(this: *const Self) -> bool { Self::relaxed_flag(this).published() }

    /// This flag is used to check that the FunctionTemplateInfo instance is not
    /// changed after it became visible to TurboFan (either set in a
    /// SharedFunctionInfo or an accessor), because TF relies on immutability to
    /// safely read concurrently.
    #[inline]
    pub unsafe fn set_published(this: *mut Self, value: bool) {
        if Self::published(this) {
            return;
        }
        check!(
            !HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)),
            c"!HeapLayout::InReadOnlySpace(this)"
        );
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).with_published(value));
    }

    /// This specifies the permissible range of instance type of objects that can
    /// be allowed to be used as receivers with the given template.
    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(this: *const Self) -> InstanceType {
        Self::relaxed_flag(this).allowed_receiver_instance_type_range_start()
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range_start(this: *mut Self, value: InstanceType) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).with_allowed_receiver_instance_type_range_start(value));
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(this: *const Self) -> InstanceType {
        Self::relaxed_flag(this).allowed_receiver_instance_type_range_end()
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range_end(this: *mut Self, value: InstanceType) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).with_allowed_receiver_instance_type_range_end(value));
    }

    #[inline]
    pub unsafe fn flag(this: *const Self, tag: RelaxedLoadTag) -> FunctionTemplateInfoFlags {
        __atomic_base::<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>::load(
            &raw const (*this).flag.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, value: FunctionTemplateInfoFlags, tag: RelaxedStoreTag) {
        __atomic_base::<FunctionTemplateInfoFlags, __cxx_atomic_base_impl<FunctionTemplateInfoFlags>>::store(
            &raw mut (*this).flag.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// For ease of use of the BITFIELD macro.
    #[inline]
    pub unsafe fn relaxed_flag(this: *const Self) -> FunctionTemplateInfoFlags { Self::flag(this, RELAXED_LOAD) }

    #[inline]
    pub unsafe fn set_relaxed_flag(this: *mut Self, flags: FunctionTemplateInfoFlags) {
        Self::set_flag(this, flags, RELAXED_STORE);
    }

    /// C function pointer that can be called from native code.
    #[inline]
    pub unsafe fn callback(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_2::load(&raw const (*this).callback, isolate)
    }

    #[inline]
    pub unsafe fn set_callback(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        ExternalPointerMember_2::store(&raw mut (*this).callback, isolate, value);
    }

    #[inline]
    pub unsafe fn init_callback(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        ExternalPointerMember_2::init(
            &raw mut (*this).callback,
            HeapObject::address(&raw const (*this).base.base.base),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(this: *mut Self, isolate: IsolateForSandbox) {
        ExternalPointerMember_2::remove_callback_redirection_for_serialization(&raw mut (*this).callback, isolate);
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(this: *mut Self, isolate: IsolateForSandbox) {
        ExternalPointerMember_2::restore_callback_redirection_after_deserialization(&raw mut (*this).callback, isolate);
    }

    #[inline]
    pub unsafe fn has_callback<IsolateT: Copy>(this: *const Self, isolate: *mut IsolateT) -> bool {
        !is_the_hole_object(Self::callback_data(this, ACQUIRE_LOAD))
    }

    #[inline]
    pub unsafe fn ensure_function_template_rare_data(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
    ) -> Tagged<FunctionTemplateRareData> {
        let extra = Self::rare_data(function_template_info.arrow().arrow().arrow(), ACQUIRE_LOAD).base;
        if is_undefined(extra) {
            Self::allocate_function_template_rare_data(isolate, function_template_info)
        } else {
            cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
        }
    }

    /// ObjectTemplateInfo or Undefined, used for the prototype property of the
    /// resulting JSFunction instance of this FunctionTemplate.
    #[inline]
    pub unsafe fn get_prototype_template(this: *const Self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, ObjectTemplateInfo>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::prototype_template(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_prototype_template(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        prototype_template: DirectHandle<Union<Undefined, ObjectTemplateInfo>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_prototype_template(
            rare_data.arrow(),
            prototype_template.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// In the case the prototype_template is Undefined we use the
    /// prototype_provider_template to retrieve the instance prototype. Either
    /// contains an FunctionTemplateInfo or Undefined.
    #[inline]
    pub unsafe fn get_prototype_provider_template(this: *const Self) -> TaggedUnion<Union<Undefined, Self>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, Self>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::prototype_provider_template(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_prototype_provider_template(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        prototype_provider_template: DirectHandle<Union<Undefined, Self>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_prototype_provider_template(
            rare_data.arrow(),
            prototype_provider_template.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Used to create prototype chains. The parent_template's prototype is set as
    /// __proto__ of this FunctionTemplate's instance prototype. Is either a
    /// FunctionTemplateInfo or Undefined.
    #[inline]
    pub unsafe fn get_parent_template(this: *const Self) -> TaggedUnion<Union<Undefined, Self>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, Self>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::parent_template(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_parent_template(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        parent_template: DirectHandle<Union<Undefined, Self>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_parent_template(
            rare_data.arrow(),
            parent_template.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns an InterceptorInfo or Undefined for named properties.
    #[inline]
    pub unsafe fn get_named_property_handler(this: *const Self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, InterceptorInfo>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::named_property_handler(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_named_property_handler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        named_property_handler: DirectHandle<Union<Undefined, InterceptorInfo>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_named_property_handler(
            rare_data.arrow(),
            named_property_handler.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns an InterceptorInfo or Undefined for indexed properties/elements.
    #[inline]
    pub unsafe fn get_indexed_property_handler(this: *const Self) -> TaggedUnion<Union<Undefined, InterceptorInfo>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, InterceptorInfo>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::indexed_property_handler(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_indexed_property_handler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        indexed_property_handler: DirectHandle<Union<Undefined, InterceptorInfo>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_indexed_property_handler(
            rare_data.arrow(),
            indexed_property_handler.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// An ObjectTemplateInfo that is used when instantiating the JSFunction
    /// associated with this FunctionTemplateInfo. Contains either an
    /// ObjectTemplateInfo or Undefined. A default instance_template is assigned
    /// upon first instantiation if it's Undefined.
    #[inline]
    pub unsafe fn get_instance_template(this: *const Self) -> TaggedUnion<Union<Undefined, ObjectTemplateInfo>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, ObjectTemplateInfo>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::instance_template(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_instance_template(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        instance_template: DirectHandle<Union<Undefined, ObjectTemplateInfo>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_instance_template(
            rare_data.arrow(),
            instance_template.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Either a FunctionTemplateInfo or Undefined. If an instance_call_handler is
    /// provided the instances created from the associated JSFunction are marked as
    /// callable.
    #[inline]
    pub unsafe fn get_instance_call_handler(this: *const Self) -> TaggedUnion<Union<Undefined, Self>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, Self>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::instance_call_handler(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_instance_call_handler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        instance_call_handler: DirectHandle<Union<Undefined, Self>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_instance_call_handler(
            rare_data.arrow(),
            instance_call_handler.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn get_access_check_info(this: *const Self) -> TaggedUnion<Union<Undefined, AccessCheckInfo>> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <TaggedUnion<Union<Undefined, AccessCheckInfo>>>::from_tagged::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::access_check_info(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_access_check_info(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        access_check_info: DirectHandle<Union<Undefined, AccessCheckInfo>>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_access_check_info(
            rare_data.arrow(),
            access_check_info.deref_3(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn get_c_function_overloads(this: *const Self) -> Tagged<FixedArray> {
        let extra = Self::rare_data(this, ACQUIRE_LOAD).base;
        let undefined = <Tagged<Undefined>>::from_tagged_read_only(get_read_only_roots().undefined_value());
        if extra.base.eq(undefined.base.base) {
            <Tagged<FixedArray>>::from_tagged_read_only(get_read_only_roots().empty_fixed_array())
        } else {
            FunctionTemplateRareData::c_function_overloads(
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(extra)
                    .arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn set_c_function_overloads(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        c_function_overloads: DirectHandle<FixedArray>,
    ) {
        let rare_data = Self::ensure_function_template_rare_data(isolate, function_template_info);
        FunctionTemplateRareData::set_c_function_overloads(
            rare_data.arrow(),
            c_function_overloads.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_instance_type(this: *mut Self, api_instance_type: i32) {
        // Translate |api_instance_type| value from range
        // [Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
        //  Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE] to range
        // [Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType].
        // NO_JS_API_OBJECT_TYPE must correspond to JS_API_OBJECT_TYPE.
        const { assert!(Self::NO_JS_API_OBJECT_TYPE == 0) };
        const { assert!(instance_types::JS_API_OBJECT_TYPE as i32 == crate::instance_types::api::kFirstJSApiObjectType) };
        Self::set_instance_type_instance_type(
            this,
            api_instance_type.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range(
        this: *mut Self,
        api_instance_type_start: i32,
        api_instance_type_end: i32,
    ) {
        // Translate |api_instance_type_start| and |api_instance_type_end| values
        // from range [Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
        //             Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE] to range
        // [Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType].
        // NO_JS_API_OBJECT_TYPE must correspond to JS_API_OBJECT_TYPE.
        const { assert!(Self::NO_JS_API_OBJECT_TYPE == 0) };
        const { assert!(instance_types::JS_API_OBJECT_TYPE as i32 == crate::instance_types::api::kFirstJSApiObjectType) };
        Self::set_allowed_receiver_instance_type_range_start(
            this,
            api_instance_type_start.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
        Self::set_allowed_receiver_instance_type_range_end(
            this,
            api_instance_type_end.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
    }

    /// Returns parent function template or a null FunctionTemplateInfo.
    #[inline]
    pub unsafe fn get_parent(this: *mut Self, isolate: *mut Isolate) -> Tagged<Self> {
        let parent = TaggedObject::from_tagged_impl(Self::get_parent_template(this).base.base);
        if is_undefined_object(parent) {
            <Tagged<Self>>::new()
        } else {
            cast::<TaggedObject, Tagged<Self>, Self, Object>(parent)
        }
    }
}

rt::forward!(FunctionTemplateInfo as GetParent: get_parent(this: *mut Self, isolate: *mut Isolate) -> Tagged<FunctionTemplateInfo> = Self::get_parent);

impl ObjectTemplateInfo {
    /// Starting from given object template's constructor walk up the inheritance
    /// chain till a function template that has an instance template is found.
    #[inline]
    pub unsafe fn get_parent(this: *mut Self, isolate: *mut Isolate) -> Tagged<Self> {
        let maybe_ctor = TaggedObject::from_tagged_impl(Self::constructor(this).base.base);
        if is_undefined_object(maybe_ctor) {
            return <Tagged<Self>>::new();
        }
        let mut constructor_val =
            cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(maybe_ctor);
        loop {
            constructor_val = FunctionTemplateInfo::get_parent(constructor_val.arrow(), isolate);
            if constructor_val.base.is_null() {
                return <Tagged<Self>>::new();
            }
            let maybe_obj = TaggedObject::from_tagged_impl(
                FunctionTemplateInfo::get_instance_template(constructor_val.arrow()).base.base,
            );
            if !is_undefined_object(maybe_obj) {
                return cast::<TaggedObject, Tagged<Self>, Self, Object>(maybe_obj);
            }
        }
    }
}

rt::forward!(ObjectTemplateInfo as GetParent: get_parent(this: *mut Self, isolate: *mut Isolate) -> Tagged<ObjectTemplateInfo> = Self::get_parent);

impl ObjectTemplateInfo {
    #[inline]
    pub unsafe fn embedder_field_count(this: *const Self) -> i32 { Self::data(this).embedder_field_count() }

    #[inline]
    pub unsafe fn set_embedder_field_count(this: *mut Self, count: i32) {
        Self::set_data(this, Self::data(this).with_embedder_field_count(count));
    }

    #[inline]
    pub unsafe fn immutable_proto(this: *const Self) -> bool { Self::data(this).is_immutable_prototype() }

    #[inline]
    pub unsafe fn set_immutable_proto(this: *mut Self, immutable: bool) {
        Self::set_data(this, Self::data(this).with_is_immutable_prototype(immutable));
    }

    #[inline]
    pub unsafe fn code_like(this: *const Self) -> bool { Self::data(this).is_code_kind() }

    #[inline]
    pub unsafe fn set_code_like(this: *mut Self, is_code_like: bool) {
        Self::set_data(this, Self::data(this).with_is_code_kind(is_code_like));
    }
}

impl FunctionTemplateInfo {
    /// Returns true if |object| is an instance of this function template.
    #[inline]
    pub unsafe fn is_template_for(this: *const Self, object: Tagged<JSObject>) -> bool {
        Self::is_template_for_map(this, HeapObject::map(object.arrow() as *const HeapObject))
    }
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn template_info_flags(this: *const Self) -> TemplateInfoFlags { (*this).template_info_flags.load() }

    #[inline]
    pub unsafe fn set_template_info_flags(this: *mut Self, value: TemplateInfoFlags) {
        SmiBitFieldMember::<TemplateInfoFlags>::store(&raw mut (*this).template_info_flags, value);
    }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { Self::template_info_flags(this).is_cacheable() }

    #[inline]
    pub unsafe fn set_is_cacheable(this: *mut Self, is_cacheable: bool) {
        Self::set_template_info_flags(this, Self::template_info_flags(this).with_is_cacheable(is_cacheable));
    }

    #[inline]
    pub unsafe fn should_promote_to_read_only(this: *const Self) -> bool {
        Self::template_info_flags(this).should_promote_to_read_only()
    }

    #[inline]
    pub unsafe fn set_should_promote_to_read_only(this: *mut Self, should_promote_to_read_only: bool) {
        Self::set_template_info_flags(
            this,
            Self::template_info_flags(this).with_should_promote_to_read_only(should_promote_to_read_only),
        );
    }

    #[inline]
    pub unsafe fn serial_number(this: *const Self) -> u32 { Self::template_info_flags(this).serial_number() }

    #[inline]
    pub unsafe fn set_serial_number(this: *mut Self, value: u32) {
        Self::set_template_info_flags(this, Self::template_info_flags(this).with_serial_number(value));
    }

    #[inline]
    pub unsafe fn get_hash(this: *const Self) -> u32 { smi_hash32(Self::serial_number(this)) }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn class_name(this: *const Self) -> TaggedUnion<Union<String, Undefined>> { (*this).class_name.load_2() }

    #[inline]
    pub unsafe fn set_class_name(
        this: *mut Self,
        value: TaggedUnion<Union<String, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<String, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).class_name,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interface_name(this: *const Self) -> TaggedUnion<Union<String, Undefined>> {
        (*this).interface_name.load_2()
    }

    #[inline]
    pub unsafe fn set_interface_name(
        this: *mut Self,
        value: TaggedUnion<Union<String, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<String, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).interface_name,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> TaggedUnion<Union<Self, Undefined>> { (*this).signature.load_2() }

    #[inline]
    pub unsafe fn set_signature(this: *mut Self, value: TaggedUnion<Union<Self, Undefined>>, mode: WriteBarrierMode) {
        <TaggedMember<Union<Self, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).signature,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn rare_data(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> TaggedUnion<Union<FunctionTemplateRareData, Undefined>> {
        <TaggedMember<Union<FunctionTemplateRareData, Undefined>>>::acquire_load::<
            TaggedUnion<Union<FunctionTemplateRareData, Undefined>>,
        >(&raw const (*this).rare_data)
    }

    #[inline]
    pub unsafe fn set_rare_data(
        this: *mut Self,
        value: TaggedUnion<Union<FunctionTemplateRareData, Undefined>>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<FunctionTemplateRareData, Undefined>>>::release_store::<
            TaggedUnion<Union<FunctionTemplateRareData, Undefined>>,
        >(&raw mut (*this).rare_data, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> TaggedUnion<Union<SharedFunctionInfo, Undefined>> {
        (*this).shared_function_info.load_2()
    }

    #[inline]
    pub unsafe fn set_shared_function_info(
        this: *mut Self,
        value: TaggedUnion<Union<SharedFunctionInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<SharedFunctionInfo, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).shared_function_info,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cached_property_name(this: *const Self) -> TaggedObject { (*this).cached_property_name.load_object() }

    #[inline]
    pub unsafe fn set_cached_property_name(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(
            &raw mut (*this).cached_property_name,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn callback_data(this: *const Self, tag: AcquireLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::acquire_load::<TaggedObject>(&raw const (*this).callback_data)
    }

    #[inline]
    pub unsafe fn set_callback_data(
        this: *mut Self,
        value: TaggedObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).callback_data,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i16 { (*this).length }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i16) { (*this).length = value; }

    #[inline]
    pub unsafe fn instance_type(this: *const Self) -> InstanceType { (*this).instance_type }

    #[inline]
    pub unsafe fn set_instance_type_instance_type(this: *mut Self, value: InstanceType) {
        (*this).instance_type = value;
    }

    #[inline]
    pub unsafe fn exception_context(this: *const Self) -> u32 { (*this).exception_context }

    #[inline]
    pub unsafe fn set_exception_context(this: *mut Self, value: u32) { (*this).exception_context = value; }
}

impl ObjectTemplateInfo {
    #[inline]
    pub unsafe fn constructor(this: *const Self) -> TaggedUnion<Union<FunctionTemplateInfo, Undefined>> {
        (*this).constructor.load_2()
    }

    #[inline]
    pub unsafe fn set_constructor(
        this: *mut Self,
        value: TaggedUnion<Union<FunctionTemplateInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<FunctionTemplateInfo, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).constructor,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> ObjectTemplateInfoFlags { (*this).data.load() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: ObjectTemplateInfoFlags) {
        SmiBitFieldMember::<ObjectTemplateInfoFlags>::store(&raw mut (*this).data, value);
    }
}

impl DictionaryTemplateInfo {
    #[inline]
    pub unsafe fn property_names(this: *const Self) -> Tagged<FixedArray> { (*this).property_names.load() }

    #[inline]
    pub unsafe fn set_property_names(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).property_names, &raw mut (*this).base.base, value, mode);
    }
}

impl TemplateInfoWithProperties {
    #[inline]
    pub unsafe fn number_of_properties(this: *const Self) -> i32 { (*this).number_of_properties.load_smi().value() }

    #[inline]
    pub unsafe fn set_number_of_properties(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).number_of_properties,
            &raw mut (*this).base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn property_list(this: *const Self) -> TaggedUnion<Union<ArrayList, Undefined>> {
        (*this).property_list.load_2()
    }

    #[inline]
    pub unsafe fn set_property_list(
        this: *mut Self,
        value: TaggedUnion<Union<ArrayList, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<ArrayList, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).property_list,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn property_accessors(this: *const Self) -> TaggedUnion<Union<ArrayList, Undefined>> {
        (*this).property_accessors.load_2()
    }

    #[inline]
    pub unsafe fn set_property_accessors(
        this: *mut Self,
        value: TaggedUnion<Union<ArrayList, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<ArrayList, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).property_accessors,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn has_instance_type(this: *mut Self) -> bool {
        Self::instance_type(this) as i32 != Self::NO_JS_API_OBJECT_TYPE
    }

    pub unsafe fn get_or_create_shared_function_info_isolate(
        isolate: *mut Isolate,
        info: DirectHandle<Self>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> Handle<SharedFunctionInfo> {
        let current_info =
            TaggedObject::from_tagged_impl(Self::shared_function_info(info.arrow().arrow().arrow()).base.base);
        if is_shared_function_info(current_info) {
            return handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(current_info),
                isolate,
            );
        }
        let mut name = DirectHandle::<Name>::new();
        let name_string: DirectHandle<String> =
            if maybe_name.to_handle(&raw mut name) && is_string_heap_object(name.deref().base) {
                cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(name)
            } else if is_string_heap_object(Self::class_name(info.arrow().arrow().arrow()).base) {
                direct_handle_tagged::<Tagged<String>, String>(
                    cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                        Self::class_name(info.arrow().arrow().arrow()),
                    ),
                    isolate,
                )
            } else {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            };
        let mut function_kind = FunctionKind::NormalFunction;
        if Self::remove_prototype(info.arrow().arrow().arrow()) {
            function_kind = FunctionKind::ConciseMethod;
        } else {
            function_kind = FunctionKind::NormalFunction;
        }
        let sfi = Factory::new_shared_function_info_for_api_function(
            Isolate::factory(isolate),
            MaybeDirectHandle::<String>::from_direct_handle(name_string),
            info,
            function_kind,
        );
        Self::set_shared_function_info(
            info.arrow().arrow().arrow(),
            <TaggedUnion<Union<SharedFunctionInfo, Undefined>>>::from_tagged::<SharedFunctionInfo>(sfi.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        sfi
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(FunctionTemplateInfo as GetOrCreateSharedFunctionInfo<Isolate, MaybeDirectHandle<Name>>: get_or_create_shared_function_info(isolate: *mut Isolate, info: DirectHandle<FunctionTemplateInfo>, maybe_name: MaybeDirectHandle<Name>) -> Handle<SharedFunctionInfo> = Self::get_or_create_shared_function_info_isolate);

impl FunctionTemplateInfo {
    pub unsafe fn is_template_for_map(this: *const Self, map: Tagged<Map>) -> bool {
        // There is a constraint on the object; check.
        if !is_js_object_map(map) {
            return false;
        }
        // Fetch the constructor function of the object.
        let cons_obj = Map::get_constructor(map.arrow());
        let mut type_ = TaggedObject::new();
        if is_js_function(cons_obj) {
            let fun = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(cons_obj);
            if !SharedFunctionInfo::is_api_function(JSFunction::shared(fun.arrow()).arrow()) {
                return false;
            }
            TaggedObject::assign(
                &raw mut type_,
                SharedFunctionInfo::api_func_data(JSFunction::shared(fun.arrow()).arrow()).base.base,
            );
        } else if is_function_template_info(cons_obj) {
            TaggedObject::assign(&raw mut type_, cast::<TaggedObject, Tagged<Self>, Self, Object>(cons_obj).base.base);
        } else {
            return false;
        }
        // Iterate through the chain of inheriting function templates to
        // see if the required one occurs.
        while is_function_template_info(type_) {
            if eq_tagged_impl(type_.base, &raw const (*this).base.base.base) {
                return true;
            }
            TaggedObject::assign(
                &raw mut type_,
                Self::get_parent_template(cast::<TaggedObject, Tagged<Self>, Self, Object>(type_).arrow()).base.base,
            );
        }
        // Didn't find the required type in the inheritance chain.
        false
    }

    /// Returns true if |object| is an API object and is constructed by this
    /// particular function template (skips walking up the chain of inheriting
    /// functions that is done by is_template_for).
    pub unsafe fn is_leaf_template_for_api_object(this: *const Self, object: TaggedObject) -> bool {
        if !is_js_api_object(object) {
            return false;
        }
        let mut result = false;
        let map = HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object).arrow());
        let constructor_obj = Map::get_constructor(map.arrow());
        if is_js_function(constructor_obj) {
            let fun = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(constructor_obj);
            result = eq(
                &raw const (*this).base.base.base,
                SharedFunctionInfo::api_func_data(JSFunction::shared(fun.arrow()).arrow()).base.base,
            );
        } else if is_function_template_info(constructor_obj) {
            result = eq(&raw const (*this).base.base.base, constructor_obj.base);
        }
        result
    }

    pub unsafe fn seal_and_prepare_for_promotion_to_read_only(isolate: *mut Isolate, info: DirectHandle<Self>) {
        if TemplateInfo::should_promote_to_read_only(info.arrow().arrow().arrow() as *const TemplateInfo) {
            return;
        }
        check!(!HeapLayout::in_read_only_space(info.deref().base), c"!HeapLayout::InReadOnlySpace(*info)");
        TemplateInfo::ensure_has_serial_number(info.arrow().arrow().arrow() as *mut TemplateInfo, isolate);
        Self::get_or_create_shared_function_info_isolate(
            isolate,
            info,
            MaybeDirectHandle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        );
        TemplateInfo::set_should_promote_to_read_only(info.arrow().arrow().arrow() as *mut TemplateInfo, true);
        Self::set_published(info.arrow().arrow().arrow(), true);
    }

    pub unsafe fn allocate_function_template_rare_data(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
    ) -> Tagged<FunctionTemplateRareData> {
        let rare_data = FactoryBase::<Factory>::new_function_template_rare_data::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        );
        Self::set_rare_data(
            function_template_info.arrow().arrow().arrow(),
            <TaggedUnion<Union<FunctionTemplateRareData, Undefined>>>::from_tagged::<FunctionTemplateRareData>(
                rare_data.deref(),
            ),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rare_data.deref()
    }

    /// Helper function for cached accessors.
    pub unsafe fn try_get_cached_property_name(
        isolate: *mut Isolate,
        mut getter: TaggedObject,
    ) -> optional<Tagged<Name>> {
        if !is_function_template_info(getter) {
            if !is_js_function(getter) {
                return optional::new();
            }
            let info = JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(getter).arrow());
            if !SharedFunctionInfo::is_api_function(info.arrow()) {
                return optional::new();
            }
            TaggedObject::assign(&raw mut getter, SharedFunctionInfo::api_func_data(info.arrow()).base.base);
        }
        // Check if the accessor uses a cached property.
        let maybe_name = Self::cached_property_name(cast::<TaggedObject, Tagged<Self>, Self, Object>(getter).arrow());
        if is_the_hole_object(maybe_name) {
            return optional::new();
        }
        optional::from_v(cast::<TaggedObject, Tagged<Name>, Name, Object>(maybe_name))
    }

    /// Fast API overloads.
    pub unsafe fn get_c_functions_count(this: *const Self) -> u32 {
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            cast::<Tagged<FixedArray>, Tagged<FixedArray>, FixedArray, FixedArray>(Self::get_c_function_overloads(this))
                .arrow() as *const FixedArrayBase,
        ))
    }

    pub unsafe fn get_c_function(this: *const Self, index: u32) -> CFunctionWithSignature {
        let c_function = Foreign::foreign_address::<{ C_FUNCTION_TAG }>(
            cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<Tagged<FixedArray>, Tagged<FixedArray>, FixedArray, FixedArray>(Self::get_c_function_overloads(
                    this,
                ))
                .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ))
            .arrow(),
        ) as *const CFunction;
        CFunctionWithSignature::new((*c_function).get_address() as usize, (*c_function).get_type_info())
    }
}

impl ObjectTemplateInfo {
    pub unsafe fn seal_and_prepare_for_promotion_to_read_only(isolate: *mut Isolate, info: DirectHandle<Self>) {
        if TemplateInfo::should_promote_to_read_only(info.arrow().arrow().arrow() as *const TemplateInfo) {
            return;
        }
        check!(!HeapLayout::in_read_only_space(info.deref().base), c"!HeapLayout::InReadOnlySpace(*info)");
        TemplateInfo::ensure_has_serial_number(info.arrow().arrow().arrow() as *mut TemplateInfo, isolate);
        TemplateInfo::set_should_promote_to_read_only(info.arrow().arrow().arrow() as *mut TemplateInfo, true);
    }
}

impl DictionaryTemplateInfo {
    pub unsafe fn create(
        isolate: *mut Isolate,
        names: *const span<string_view, *const string_view>,
    ) -> DirectHandle<Self> {
        let property_names = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            (*names).size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut index: i32 = 0;
        let mut unused_array_index: u32 = 0;
        for name in rt::each((*names).begin().__i, (*names).end().__i) {
            let internalized_name =
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    *name,
                ));
            // Check that property name cannot be used as index.
            check!(
                !String::as_array_index(internalized_name.arrow().arrow().arrow(), &raw mut unused_array_index),
                c"!internalized_name->AsArrayIndex(&unused_array_index)"
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                property_names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index as u32,
                TaggedObject::from_tagged_impl(internalized_name.deref().base.base),
                DEFAULT_MODE,
            );
            index = index.wrapping_add(1);
        }
        Factory::new_dictionary_template_info(Isolate::factory(isolate), property_names)
    }
}

pub unsafe fn create_slow_js_object_with_properties(
    isolate: *mut Isolate,
    property_names: DirectHandle<FixedArray>,
    property_values: *const span<MaybeLocal<Value>>,
    num_properties_set: i32,
) -> DirectHandle<JSObject> {
    let object = DirectHandle::<JSObject>::from_handle(Factory::new_slow_js_object_from_map_with_capacity(
        Isolate::factory(isolate),
        DirectHandle::<Map>::from_handle(Isolate::slow_object_with_object_prototype_map(isolate)),
        num_properties_set,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mut properties = handle::<Tagged<NameDictionary>, NameDictionary>(
        cast::<
            TaggedUnionSwissNameDictionary,
            Tagged<NameDictionary>,
            NameDictionary,
            Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>,
        >(JSReceiver::raw_properties_or_hash(object.arrow().arrow().arrow() as *const JSReceiver)),
        isolate,
    );
    let mut i: i32 = 0;
    while i < (*property_values).size() as i32 {
        'next: {
            let mut property_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local((*property_values).index(i as usize), &raw mut property_value) {
                break 'next;
            }
            properties = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_handle::<
                BaseShape<DirectHandle<Name>>,
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(
                isolate,
                properties,
                DirectHandle::<Name>::from_handle_string(cast::<Handle<Object>, Handle<String>, String, Object>(
                    handle::<TaggedObject, Object>(
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            property_names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i as u32,
                        ),
                        isolate,
                    ),
                )),
                Utils::open_direct_handle_data(Local::<Value>::deref(&raw const property_value) as *const Data),
                PropertyDetails::empty(PropertyCellType::NO_CELL),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .to_handle_checked();
        }
        i += 1;
    }
    JSReceiver::set_raw_properties_or_hash(
        object.arrow().arrow().arrow() as *mut JSReceiver,
        TaggedUnionSwissNameDictionary::from_tagged::<NameDictionary>(properties.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    object
}

impl DictionaryTemplateInfo {
    pub unsafe fn new_instance(
        context: DirectHandle<NativeContext>,
        self_: DirectHandle<Self>,
        property_values: *const span<MaybeLocal<Value>>,
    ) -> DirectHandle<JSObject> {
        let isolate = Isolate::Current();
        let property_names =
            DirectHandle::<FixedArray>::with_object(Self::property_names(self_.arrow().arrow().arrow()), isolate);
        let property_names_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            property_names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let _cmp = cmp_eq_impl_u32(property_names_len, (*property_values).size());
        rt::check!(_cmp, v8_fatal, c"property_names_len == property_values.size()");
        let num_properties_set = count_if::<MaybeLocal<Value>, NewInstanceClosure>(
            (*property_values).begin(),
            (*property_values).end(),
            NewInstanceClosure { _empty: 0 },
        ) as u32;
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
                MaybeDirectHandle::<Map>::from_maybe_handle(TemplateInfo::probe_instantiations_cache_as::<Map>(
                    isolate,
                    context,
                    DirectHandle::<TemplateInfo>::from_direct_handle_dictionary_template_info(self_),
                    CachingMode::Unlimited,
                ));
        }
        let mut cached_map = DirectHandle::<Map>::new();
        if can_use_map_cache && maybe_cached_map.to_handle(&raw mut cached_map) {
            let mut can_use_cached_map = !Map::is_deprecated(cached_map.arrow().arrow().arrow());
            if can_use_cached_map {
                // Verify that the cached map can be reused.
                let descriptors = handle::<Tagged<DescriptorArray>, DescriptorArray>(
                    Map::instance_descriptors(cached_map.arrow().arrow().arrow()),
                    isolate,
                );
                let mut i: i32 = 0;
                while i < (*property_values).size() as i32 {
                    let value = Utils::open_direct_handle_data(Local::<Value>::deref(
                        &MaybeLocal::<Value>::to_local_checked((*property_values).index(i as usize)),
                    ) as *const Data);
                    let descriptor = InternalIndex::new(i as usize);
                    let details = DescriptorArray::get_details(descriptors.arrow().arrow(), descriptor);
                    if !Object::fits_representation(value.deref_object(), details.representation(), true)
                        || !FieldType::now_contains(
                            DescriptorArray::get_field_type(descriptors.arrow().arrow(), descriptor),
                            value,
                        )
                    {
                        can_use_cached_map = false;
                        break;
                    }
                    // Double representation means mutable heap number. In this case we need
                    // to allocate a new heap number to put in the dictionary.
                    if details.representation().equals(Representation::double()) {
                        // We allowed coercion in `fits_representation` above which means that
                        // we may deal with a Smi here.
                        *(*property_values).index(i as usize) = MaybeLocal::<Value>::from_local_2::<Number>(
                            to_api_handle::<Number>(DirectHandle::<Object>::from_handle_heap_number(
                                FactoryBase::<Factory>::new_heap_number_young(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    Object::number_value(cast::<
                                        TaggedObject,
                                        TaggedUnion<union::Number, TaggedObject>,
                                        union::Number,
                                        Object,
                                    >(value.deref_object())),
                                ),
                            )),
                        );
                    }
                    i += 1;
                }
                if can_use_cached_map {
                    // Create the object from the cached map.
                    check!(!Map::is_deprecated(cached_map.arrow().arrow().arrow()), c"!cached_map->is_deprecated()");
                    let _cmp = cmp_eq_impl_js_object(
                        Context::object_function_prototype(context.arrow().arrow().arrow() as *const Context),
                        Map::prototype(cached_map.arrow().arrow().arrow()),
                    );
                    rt::check!(_cmp, v8_fatal, c"context->object_function_prototype() == cached_map->prototype()");
                    let object = Factory::new_js_object_from_map(
                        Isolate::factory(isolate),
                        cached_map,
                        AllocationType::Young,
                        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    );
                    let mut i: i32 = 0;
                    while i < (*property_values).size() as i32 {
                        let mut property_value =
                            MaybeLocal::<Value>::to_local_checked((*property_values).index(i as usize));
                        let value = Utils::open_direct_handle_data(
                            Local::<Value>::deref(&raw const property_value) as *const Data
                        );
                        let index = FieldIndex::for_property_index(cached_map.deref(), i, Representation::tagged());
                        JSObject::fast_property_at_put(
                            object.arrow().arrow(),
                            index,
                            value.deref_object(),
                            WriteBarrierMode::SKIP_WRITE_BARRIER,
                        );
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
                DirectHandle::<TemplateInfo>::from_direct_handle_dictionary_template_info(self_),
                CachingMode::Unlimited,
            );
        }
        // General case: We either don't have a cached map, or it is unusable for the
        // values provided.
        let mut current_map = DirectHandle::<Map>::from_handle(Factory::object_literal_map_from_cache(
            Isolate::factory(isolate),
            context,
            num_properties_set as i32,
        ));
        let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            current_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut current_property_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*property_values).size() as i32 {
            'next: {
                let mut property_value = Local::<Value>::new();
                if !MaybeLocal::<Value>::to_local((*property_values).index(i as usize), &raw mut property_value) {
                    break 'next;
                }
                let name = cast::<Handle<Object>, Handle<String>, String, Object>(handle::<TaggedObject, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        property_names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ),
                    isolate,
                ));
                let value =
                    Utils::open_direct_handle_data(Local::<Value>::deref(&raw const property_value) as *const Data);
                let attributes = NONE;
                let constness = PropertyConstness::Const;
                current_map = Map::transition_to_data_property(
                    isolate,
                    current_map,
                    DirectHandle::<Name>::from_handle_string(name),
                    value,
                    attributes,
                    constness,
                    StoreOrigin::Named,
                );
                if Map::is_dictionary_map(current_map.arrow().arrow().arrow()) {
                    return create_slow_js_object_with_properties(
                        isolate,
                        property_names,
                        property_values,
                        num_properties_set as i32,
                    );
                }
                JSObject::migrate_to_map(isolate, object, current_map, 0);
                let details = Map::get_last_descriptor_details(current_map.arrow().arrow().arrow());
                JSObject::write_to_field(
                    object.arrow().arrow().arrow(),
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
                DirectHandle::<TemplateInfo>::from_direct_handle_dictionary_template_info(self_),
                CachingMode::Unlimited,
                DirectHandle::<Object>::from_direct_handle_map(direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                    isolate,
                )),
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
    pub unsafe fn call(this: *const Self, maybe_value: MaybeLocal<Value>) -> bool { !maybe_value.is_empty() }
}

rt::forward!(NewInstanceClosure as CallWithArgsAndArgs<MaybeLocal<Value>, bool, MaybeLocal<Value>, (), 0, 0, 0>: call(this: *const Self, maybe_value: MaybeLocal<Value>) -> bool = Self::call);

impl TemplateInfo {
    pub unsafe fn probe_instantiations_cache(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
    ) -> MaybeHandle<Object> {
        let serial_number = Self::serial_number(info.arrow().arrow().arrow());
        if serial_number == Self::UNINITIALIZED_SERIAL_NUMBER as u32 {
            return MaybeHandle::new();
        }
        if serial_number < Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32 {
            let fast_cache =
                Context::fast_template_instantiations_cache(native_context.arrow().arrow().arrow() as *const Context);
            let object = <TaggedArrayBase<FixedArray, Object>>::get(
                fast_cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                serial_number,
            );
            if is_the_hole_object(object) {
                return MaybeHandle::new();
            }
            return MaybeHandle::from_handle::<Object>(handle::<TaggedObject, Object>(object, isolate));
        }
        let cache =
            Context::slow_template_instantiations_cache(native_context.arrow().arrow().arrow() as *const Context);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        // Instead of detouring via Object::get_hash() load the hash directly.
        let hash = Self::get_hash(info.arrow().arrow().arrow());
        let entry = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(
            cache.arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
            roots,
            DirectHandle::<Object>::from_direct_handle_template_info(info),
            hash as i32,
        );
        if entry.is_found() {
            return MaybeHandle::from_handle::<Object>(handle::<TaggedObject, Object>(
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::value_at(
                    cache.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                    entry,
                ),
                isolate,
            ));
        }
        MaybeHandle::new()
    }

    pub unsafe fn cache_template_instantiation(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
        object: DirectHandle<Object>,
    ) {
        let serial_number = Self::ensure_has_serial_number(info.arrow().arrow().arrow(), isolate);
        if serial_number < Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32 {
            let fast_cache = handle::<Tagged<FixedArray>, FixedArray>(
                Context::fast_template_instantiations_cache(native_context.arrow().arrow().arrow() as *const Context),
                isolate,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                fast_cache.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                serial_number,
                object.deref_object(),
                DEFAULT_MODE,
            );
            return;
        }
        let cache = handle::<Tagged<EphemeronHashTable>, EphemeronHashTable>(
            Context::slow_template_instantiations_cache(native_context.arrow().arrow().arrow() as *const Context),
            isolate,
        );
        if matches!(caching_mode, CachingMode::Unlimited)
            || HashTableBase::number_of_elements(cache.arrow().arrow() as *const HashTableBase)
                < Self::MAX_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32
        {
            // Instead of detouring via Object::get_hash() load the hash directly.
            let hash = Self::get_hash(info.arrow().arrow().arrow());
            let new_cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put_with_hash(
                isolate,
                cache,
                DirectHandle::<Object>::from_direct_handle_template_info(info),
                object,
                hash as i32,
            );
            if new_cache.deref().base.base.ne(cache.deref().base.base) {
                Context::set_slow_template_instantiations_cache(
                    native_context.arrow().arrow().arrow() as *mut Context,
                    new_cache.deref(),
                );
            }
        }
    }

    pub unsafe fn uncache_template_instantiation(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: CachingMode,
    ) {
        let serial_number = Self::serial_number(info.arrow().arrow().arrow()) as i32;
        if serial_number == Self::UNINITIALIZED_SERIAL_NUMBER {
            return;
        }
        if serial_number < Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE {
            let fast_cache =
                Context::fast_template_instantiations_cache(native_context.arrow().arrow().arrow() as *const Context);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                fast_cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                serial_number as u32,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            return;
        }
        let cache = handle::<Tagged<EphemeronHashTable>, EphemeronHashTable>(
            Context::slow_template_instantiations_cache(native_context.arrow().arrow().arrow() as *const Context),
            isolate,
        );
        // Instead of detouring via Object::get_hash() load the hash directly.
        let hash = Self::get_hash(info.arrow().arrow().arrow());
        let mut was_present = false;
        let new_cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::remove_with_hash(
            isolate,
            cache,
            DirectHandle::<Object>::from_direct_handle_template_info(info),
            &raw mut was_present,
            hash as i32,
        );
        if !new_cache.base.is_identical_to_handle_base(cache.base) {
            Context::set_slow_template_instantiations_cache(
                native_context.arrow().arrow().arrow() as *mut Context,
                new_cache.deref(),
            );
        }
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn break_at_entry(this: *mut Self, isolate: *mut Isolate) -> bool {
        let maybe_shared = TaggedObject::from_tagged_impl(Self::shared_function_info(this).base.base);
        if is_shared_function_info(maybe_shared) {
            let shared = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(maybe_shared);
            return SharedFunctionInfo::break_at_entry(shared.arrow(), isolate);
        }
        false
    }
}

impl TemplateInfo {
    /// Initializes serial number if necessary and returns it.
    pub unsafe fn ensure_has_serial_number(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let mut serial_number = Self::serial_number(this);
        if serial_number == Self::UNINITIALIZED_SERIAL_NUMBER as u32 {
            check!(
                !HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(this as *const HeapObject)),
                c"!HeapLayout::InReadOnlySpace(this)"
            );
            serial_number = Heap::get_next_template_serial_number(Isolate::heap_mut(isolate));
            Self::set_serial_number(this, serial_number);
        }
        serial_number
    }
}
