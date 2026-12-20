// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/api-callbacks-inl.h, src/objects/api-callbacks.h

use crate::include::v8_internal::{
    ACCESSOR_INFO_GETTER_TAG, ACCESSOR_INFO_SETTER_TAG, API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG, API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG,
    API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG, API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG, API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG,
    API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG, API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG, API_NAMED_PROPERTY_DELETER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG, API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG,
    API_NAMED_PROPERTY_GETTER_CALLBACK_TAG, API_NAMED_PROPERTY_QUERY_CALLBACK_TAG,
    API_NAMED_PROPERTY_SETTER_CALLBACK_TAG, Internals, NULL_ADDRESS,
};
use crate::include::v8_object::SideEffectType;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BitField,
};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::copies::base::logging::cmp_ne_impl_side_effect_type;
use crate::src::copies::lib::algorithm::fill_n_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory_base::Construct;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, try_cast_tagged};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_objects::{JSGlobalObject, JSObject};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CastTraitsJSGlobalObject, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnionForeign, TaggedUnionInterceptorInfo};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union3;
use crate::src::sandbox::external_pointer::{ExternalPointerMember, ExternalPointerMember_2};
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo {
    pub base: HeapObject,
    pub data: TaggedMember<Object>,
    pub name: TaggedMember<Name>,
    pub getter: ExternalPointerMember_2,
    pub setter: ExternalPointerMember,
    pub flags: AccessorInfoFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfoFlags {
    pub base: BitFieldGroup<AccessorInfoFlags, u32>,
}

impl AccessorInfoFlags {
    #[inline]
    pub unsafe fn setter_side_effect_type(self) -> SideEffectType {
        self.base.get::<SideEffectType, 4, 2, { <BitField<SideEffectType, 4, 2>>::MASK_SIDE_EFFECT_TYPE }, { BIT_FIELD_SHIFT_4 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_setter_side_effect_type(self, value: SideEffectType) -> Self {
        self.base.with::<_, 4, 2, { <BitField<SideEffectType, 4, 2>>::MASK_SIDE_EFFECT_TYPE }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(AccessorInfoFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl AccessorInfo {
    pub const OPTIONAL_PADDING_OFFSET: i32 = (offset_of!(Self, flags) + size_of::<u32>()) as i32;

    pub const OPTIONAL_PADDING_OFFSET_END: i32 = Self::OPTIONAL_PADDING_OFFSET - 1;

    pub const END_OF_STRONG_FIELDS_OFFSET: i32 = offset_of!(Self, getter) as i32;

    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckInfo {
    pub base: Struct,
    pub callback: TaggedMember<Union3<Smi, Foreign, Undefined>>,
    pub named_interceptor: TaggedMember<Union3<Smi, InterceptorInfo, Undefined>>,
    pub indexed_interceptor: TaggedMember<Union3<Smi, InterceptorInfo, Undefined>>,
    pub data: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo {
    pub base: HeapObject,
    pub data: TaggedMember<Object>,
    pub flags: InterceptorInfoFlags,
    pub getter: ExternalPointerMember_2,
    pub setter: ExternalPointerMember_2,
    pub query: ExternalPointerMember,
    pub descriptor: ExternalPointerMember,
    pub deleter: ExternalPointerMember,
    pub enumerator: ExternalPointerMember,
    pub definer: ExternalPointerMember,
    pub index_of: ExternalPointerMember,
    pub iterable_to_list: ExternalPointerMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfoFlags {
    pub base: BitFieldGroup<InterceptorInfoFlags, u32>,
}

impl InterceptorInfoFlags {
    #[inline]
    pub unsafe fn named(self) -> bool { self.base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_named(self, value: bool) -> Self {
        self.base.with::<_, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(InterceptorInfoFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl InterceptorInfo {
    pub const OPTIONAL_PADDING_OFFSET: i32 = (offset_of!(Self, flags) + size_of::<u32>()) as i32;

    pub const OPTIONAL_PADDING_OFFSET_END: i32 = Self::OPTIONAL_PADDING_OFFSET - 1;

    pub const END_OF_STRONG_FIELDS_OFFSET: i32 = offset_of!(Self, flags) as i32;

    pub const SIZE: i32 = size_of::<Self>() as i32;
}

// Make sure that Api can read Data value from both AccessorInfo and
// InterceptorInfo without checking the type.
const _: () = assert!(Internals::CALLBACK_INFO_DATA_OFFSET as usize == offset_of!(AccessorInfo, data));

const _: () = assert!(Internals::CALLBACK_INFO_DATA_OFFSET as usize == offset_of!(InterceptorInfo, data));

impl AccessCheckInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).access_check_info_map());
        TaggedMember::construct_from_read_only::<_, TaggedUnionForeign>(
            &raw mut (*this).callback,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember::construct::<TaggedObject>(&raw mut (*this).named_interceptor, Smi::zero());
        TaggedMember::construct::<TaggedObject>(&raw mut (*this).indexed_interceptor, Smi::zero());
        TaggedMember::construct_from_read_only_2(
            &raw mut (*this).data,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }
}

rt::forward!(AccessCheckInfo as Construct: construct(this: *mut Self, witness: *const AllocationWitness) = Self::construct);

impl AccessCheckInfo {
    #[inline]
    pub unsafe fn callback(this: *const Self) -> TaggedUnionForeign { (*this).callback.load_3() }

    #[inline]
    pub unsafe fn set_callback(this: *mut Self, value: TaggedUnionForeign, mode: WriteBarrierMode) {
        TaggedMember::store_heap_object_ptr_2(&raw mut (*this).callback, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn named_interceptor(this: *const Self) -> TaggedUnionInterceptorInfo {
        (*this).named_interceptor.load_3()
    }

    #[inline]
    pub unsafe fn set_named_interceptor(this: *mut Self, value: TaggedUnionInterceptorInfo, mode: WriteBarrierMode) {
        TaggedMember::store_heap_object_ptr_2(
            &raw mut (*this).named_interceptor,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_interceptor(this: *const Self) -> TaggedUnionInterceptorInfo {
        (*this).indexed_interceptor.load_3()
    }

    #[inline]
    pub unsafe fn set_indexed_interceptor(this: *mut Self, value: TaggedUnionInterceptorInfo, mode: WriteBarrierMode) {
        TaggedMember::store_heap_object_ptr_2(
            &raw mut (*this).indexed_interceptor,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> TaggedObject { (*this).data.load_object() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).data, &raw mut (*this).base.base, value, mode);
    }
}

impl AccessorInfo {
    /// AccessorInfo.
    #[inline]
    pub unsafe fn data(this: *const Self) -> TaggedObject { (*this).data.load_object() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).data, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged<Name> { (*this).name.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged<Name>, mode: WriteBarrierMode) {
        TaggedMember::store(&raw mut (*this).name, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> AccessorInfoFlags { (*this).flags }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: AccessorInfoFlags) { (*this).flags = value; }
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).data, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> InterceptorInfoFlags { (*this).flags }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: InterceptorInfoFlags) { (*this).flags = value; }
}

impl AccessorInfo {
    /// C function pointer that can be called from native code.
    #[inline]
    pub unsafe fn getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let value = Self::getter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(value)
    }

    #[inline]
    pub unsafe fn getter_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        HeapObject::read_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, getter),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn init_getter(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        HeapObject::init_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            initial_value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::init_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn init_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::getter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::redirect(value, ExternalReferenceType::DIRECT_GETTER_CALL);
        HeapObject::write_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn remove_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::getter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::unwrap_redirection(value);
        HeapObject::write_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::write_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            value,
        );
        Self::init_getter_redirection(this, isolate);
    }

    /// The field contains the address of the C function.
    #[inline]
    pub unsafe fn init_setter(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        let the_value = initial_value as *const SetSetterC2440_2 as usize;
        HeapObject::init_external_pointer_field::<{ ACCESSOR_INFO_SETTER_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, setter),
            isolate,
            the_value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const SetSetterC2440 as usize;
        HeapObject::write_external_pointer_field::<{ ACCESSOR_INFO_SETTER_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, setter),
            isolate,
            the_value,
        );
    }

    #[inline]
    pub unsafe fn setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::read_external_pointer_field::<{ ACCESSOR_INFO_SETTER_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, setter),
            isolate,
        );
        result as *mut SetSetterC2440_3 as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSetterC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSetterC2440_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSetterC2440_3 {
    pub _empty: u8,
}

impl AccessorInfo {
    #[inline]
    pub unsafe fn has_getter(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::getter(this, IsolateForSandbox::new(isolate)) != NULL_ADDRESS
    }

    #[inline]
    pub unsafe fn has_setter(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::setter(this, IsolateForSandbox::new(isolate)) != NULL_ADDRESS
    }

    #[inline]
    pub unsafe fn replace_on_access(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_replace_on_access(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<_, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_sloppy(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_sloppy(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<_, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn getter_side_effect_type(this: *const Self) -> SideEffectType {
        Self::flags(this).base.get::<SideEffectType, 2, 2, { <BitField<SideEffectType, 2, 2>>::MASK_SIDE_EFFECT_TYPE }, { BIT_FIELD_SHIFT_2 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_getter_side_effect_type(this: *mut Self, value: SideEffectType) {
        Self::set_flags(this, Self::flags(this).base.with::<_, 2, 2, { <BitField<SideEffectType, 2, 2>>::MASK_SIDE_EFFECT_TYPE }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value));
    }

    #[inline]
    pub unsafe fn setter_side_effect_type(this: *const Self) -> SideEffectType {
        Self::flags(this).setter_side_effect_type()
    }

    #[inline]
    pub unsafe fn set_setter_side_effect_type(this: *mut Self, value: SideEffectType) {
        // We do not support describing setters as having no side effect, since
        // calling set accessors must go through a store bytecode. Store bytecodes
        // support checking receivers for temporary objects, but still expect
        // the receiver to be written to.
        let _cmp = cmp_ne_impl_side_effect_type(value, SideEffectType::HasNoSideEffect);
        rt::check!(_cmp, v8_fatal, c"value != SideEffectType::kHasNoSideEffect");
        Self::set_flags(this, Self::flags(this).with_setter_side_effect_type(value));
    }

    /// The property attributes used when an API object template is instantiated
    /// for the first time. Changing of this value afterwards does not affect
    /// the actual attributes of a property.
    #[inline]
    pub unsafe fn initial_property_attributes(this: *const Self) -> PropertyAttributes {
        Self::flags(this).base.get::<PropertyAttributes, 6, 3, { BitField::<u32, 6, 3, u32>::MASK_PROPERTY_ATTRIBUTES }, { BIT_FIELD_SHIFT_6 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_initial_property_attributes(this: *mut Self, value: PropertyAttributes) {
        Self::set_flags(this, Self::flags(this).base.with_property_attributes(value));
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(this: *mut Self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        Self::remove_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(this: *mut Self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        Self::init_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        if Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET == 0 {
            return;
        }
        fill_n_u8(
            HeapObject::address(this as *const HeapObject).wrapping_add(Self::OPTIONAL_PADDING_OFFSET as usize)
                as *mut u8,
            Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET,
            &0,
        );
    }
}

impl InterceptorInfo {
    /// Convenient predicates without named/indexed prefix.
    #[inline]
    pub unsafe fn has_getter(this: *const Self) -> bool { Self::has_named_getter(this) }

    #[inline]
    pub unsafe fn has_setter(this: *const Self) -> bool { Self::has_named_setter(this) }

    #[inline]
    pub unsafe fn has_query(this: *const Self) -> bool { Self::has_named_query(this) }

    #[inline]
    pub unsafe fn has_descriptor(this: *const Self) -> bool { Self::has_named_descriptor(this) }

    #[inline]
    pub unsafe fn has_deleter(this: *const Self) -> bool { Self::has_named_deleter(this) }

    #[inline]
    pub unsafe fn has_definer(this: *const Self) -> bool { Self::has_named_definer(this) }

    #[inline]
    pub unsafe fn has_enumerator(this: *const Self) -> bool { Self::has_named_enumerator(this) }

    #[inline]
    pub unsafe fn has_index_of(this: *const Self) -> bool { Self::has_indexed_index_of(this) }

    /// Accessor callbacks for named interceptors.
    #[inline]
    pub unsafe fn has_named_getter(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, getter),
        )
    }

    #[inline]
    pub unsafe fn init_named_getter(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(this as *mut HeapObject, offset_of!(Self, getter));
    }

    #[inline]
    pub unsafe fn init_named_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_getter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::redirect(value, ExternalReferenceType::DIRECT_GETTER_CALL);
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn named_getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = Self::named_getter_raw(this, isolate);
        if result == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(result)
    }

    #[inline]
    pub unsafe fn named_getter_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        HeapObject::read_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, getter),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn remove_named_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_getter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::unwrap_redirection(value);
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            value,
        );
        Self::init_named_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn has_named_setter(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, setter),
        )
    }

    #[inline]
    pub unsafe fn init_named_setter(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(this as *mut HeapObject, offset_of!(Self, setter));
    }

    #[inline]
    pub unsafe fn init_named_setter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_setter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::redirect(value, ExternalReferenceType::DIRECT_SETTER_CALL);
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, setter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn named_setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = Self::named_setter_raw(this, isolate);
        if result == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(result)
    }

    #[inline]
    pub unsafe fn named_setter_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        HeapObject::read_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, setter),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn remove_named_setter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_setter_raw(this, isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::unwrap_redirection(value);
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, setter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, setter),
            isolate,
            value,
        );
        Self::init_named_setter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn has_named_query(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, query),
        )
    }

    #[inline]
    pub unsafe fn init_named_query(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(this as *mut HeapObject, offset_of!(Self, query));
    }

    #[inline]
    pub unsafe fn named_query(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(Self::is_named(this));
        let result = HeapObject::read_external_pointer_field_2::<61>(
            this as *const HeapObject,
            offset_of!(Self, query),
            isolate,
        );
        result as *mut SetNamedQueryC2440_2 as usize
    }

    #[inline]
    pub unsafe fn set_named_query(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const SetNamedQueryC2440 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_QUERY_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, query),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetNamedQueryC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetNamedQueryC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_descriptor(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, descriptor),
        )
    }

    #[inline]
    pub unsafe fn init_named_descriptor(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(
            this as *mut HeapObject,
            offset_of!(Self, descriptor),
        );
    }

    #[inline]
    pub unsafe fn named_descriptor(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, descriptor),
            isolate,
        );
        result as *mut NamedDescriptorC2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_descriptor(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const NamedDescriptorC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, descriptor),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDescriptorC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDescriptorC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_deleter(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, deleter),
        )
    }

    #[inline]
    pub unsafe fn init_named_deleter(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(this as *mut HeapObject, offset_of!(Self, deleter));
    }

    #[inline]
    pub unsafe fn named_deleter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_NAMED_PROPERTY_DELETER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, deleter),
            isolate,
        );
        result as *mut NamedDeleterC2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_deleter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const NamedDeleterC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_DELETER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, deleter),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDeleterC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedDeleterC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_enumerator(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, enumerator),
        )
    }

    #[inline]
    pub unsafe fn init_named_enumerator(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(
            this as *mut HeapObject,
            offset_of!(Self, enumerator),
        );
    }

    #[inline]
    pub unsafe fn named_enumerator(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, enumerator),
            isolate,
        );
        result as *mut NamedEnumeratorC2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_enumerator(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const NamedEnumeratorC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, enumerator),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedEnumeratorC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedEnumeratorC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_definer(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, definer),
        )
    }

    #[inline]
    pub unsafe fn init_named_definer(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(this as *mut HeapObject, offset_of!(Self, definer));
    }

    #[inline]
    pub unsafe fn named_definer(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, definer),
            isolate,
        );
        result as *mut SetNamedDefinerC2440_2 as usize
    }

    #[inline]
    pub unsafe fn set_named_definer(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const SetNamedDefinerC2440 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, definer),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetNamedDefinerC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetNamedDefinerC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    /// Accessor callbacks for indexed interceptors.
    #[inline]
    pub unsafe fn indexed_getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, getter),
            isolate,
        );
        result as *mut IndexedGetterC2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedGetterC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, getter),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedGetterC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedGetterC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, setter),
            isolate,
        );
        result as *mut IndexedSetterC2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedSetterC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, setter),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedSetterC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedSetterC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_query(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, query),
            isolate,
        );
        result as *mut SetIndexedQueryC2440_2 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_query(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const SetIndexedQueryC2440 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, query),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIndexedQueryC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIndexedQueryC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_descriptor(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, descriptor),
            isolate,
        );
        result as *mut SetIndexedDescriptorC2440_2 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_descriptor(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const SetIndexedDescriptorC2440 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, descriptor),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIndexedDescriptorC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIndexedDescriptorC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_deleter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, deleter),
            isolate,
        );
        result as *mut IndexedDeleterC2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_deleter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedDeleterC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, deleter),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDeleterC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDeleterC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_enumerator(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, enumerator),
            isolate,
        );
        result as *mut IndexedEnumeratorC2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_enumerator(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedEnumeratorC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, enumerator),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedEnumeratorC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedEnumeratorC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_definer(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, definer),
            isolate,
        );
        result as *mut IndexedDefinerC2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_definer(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedDefinerC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, definer),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDefinerC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedDefinerC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    /// Indexed interceptor-only callbacks.
    #[inline]
    pub unsafe fn has_indexed_index_of(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, index_of),
        )
    }

    #[inline]
    pub unsafe fn indexed_index_of(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field::<{ API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG }>(
            this as *const HeapObject,
            offset_of!(Self, index_of),
            isolate,
        );
        result as *mut IndexedIndexOfC2440 as usize
    }

    #[inline]
    pub unsafe fn init_indexed_index_of(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(
            this as *mut HeapObject,
            offset_of!(Self, index_of),
        );
    }

    #[inline]
    pub unsafe fn set_indexed_index_of(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedIndexOfC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG }>(
            this as *mut HeapObject,
            offset_of!(Self, index_of),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedIndexOfC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedIndexOfC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_indexed_iterable_to_list(this: *const Self) -> bool {
        HeapObject::is_lazily_initialized_external_pointer_field_initialized(
            this as *const HeapObject,
            offset_of!(Self, iterable_to_list),
        )
    }

    #[inline]
    pub unsafe fn indexed_iterable_to_list(this: *const Self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!Self::is_named(this));
        let result = HeapObject::read_external_pointer_field_2::<76>(
            this as *const HeapObject,
            offset_of!(Self, iterable_to_list),
            isolate,
        );
        result as *mut IndexedIterableToListC2440 as usize
    }

    #[inline]
    pub unsafe fn init_indexed_iterable_to_list(this: *mut Self) {
        HeapObject::setup_lazily_initialized_external_pointer_field(
            this as *mut HeapObject,
            offset_of!(Self, iterable_to_list),
        );
    }

    #[inline]
    pub unsafe fn set_indexed_iterable_to_list(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!Self::is_named(this) && value != NULL_ADDRESS);
        let the_value = value as *const IndexedIterableToListC2440_2 as usize;
        HeapObject::write_lazily_initialized_external_pointer_field::<
            { API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG },
        >(this as *mut HeapObject, offset_of!(Self, iterable_to_list), isolate, the_value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedIterableToListC2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedIterableToListC2440_2 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn can_intercept_symbols(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_can_intercept_symbols(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<_, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn non_masking(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_non_masking(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<_, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_named(this: *const Self) -> bool { Self::flags(this).named() }

    #[inline]
    pub unsafe fn has_no_side_effect(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_no_side_effect(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<_, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_dont_delete_property(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_dont_delete_property(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<_, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(this: *mut Self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        if Self::is_named(this) {
            Self::remove_named_getter_redirection(this, isolate);
            Self::remove_named_setter_redirection(this, isolate);
        }
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(this: *mut Self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        if Self::is_named(this) {
            Self::init_named_getter_redirection(this, isolate);
            Self::init_named_setter_redirection(this, isolate);
        }
    }

    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        if Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET == 0 {
            return;
        }
        fill_n_u8(
            HeapObject::address(this as *const HeapObject).wrapping_add(Self::OPTIONAL_PADDING_OFFSET as usize)
                as *mut u8,
            Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET,
            &0,
        );
    }
}

/// Returns holder object suitable for Api callbacks - in case the holder is
/// JSGlobalObject returns respective JSGlobalProxy.
#[inline]
pub unsafe fn get_holder_for_api(holder: Tagged<JSObject>) -> Tagged<JSObject> {
    let mut global_object = <Tagged<JSGlobalObject>>::new();
    if try_cast_tagged::<JSGlobalObject, _, _, _, CastTraitsJSGlobalObject, _>(holder, &raw mut global_object) {
        let global_proxy = JSGlobalObject::global_proxy_for_api(global_object.arrow());
        // DCHECK(!global_proxy->is_detached_from(global_object));
        return Tagged::from_tagged(global_proxy);
    }
    cast::<JSObject, JSObject, _, _>(holder)
}
