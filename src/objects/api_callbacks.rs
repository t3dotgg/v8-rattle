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
use crate::src::copies::lib::algorithm::fill_n_u8;
use crate::src::execution::isolate::Isolate;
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
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(AccessorInfo, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfoFlags {
    pub base: BitFieldGroup<AccessorInfoFlags, u32>,
}

rt::derives!(AccessorInfoFlags, base: BitFieldGroup<AccessorInfoFlags, u32>);

impl AccessorInfoFlags {
    #[inline]
    pub unsafe fn setter_side_effect_type(self) -> SideEffectType {
        self.get::<SideEffectType, 4, 2, { <BitField<SideEffectType, 4, 2>>::MASK_SIDE_EFFECT_TYPE }, { BIT_FIELD_SHIFT_4 }, 0>()
    }

    #[inline]
    pub unsafe fn with_setter_side_effect_type(self, value: SideEffectType) -> Self {
        self.with::<SideEffectType, 4, 2, { <BitField<SideEffectType, 4, 2>>::MASK_SIDE_EFFECT_TYPE }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value)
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

rt::derives!(AccessCheckInfo, base: Struct);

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

rt::derives!(InterceptorInfo, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfoFlags {
    pub base: BitFieldGroup<InterceptorInfoFlags, u32>,
}

rt::derives!(InterceptorInfoFlags, base: BitFieldGroup<InterceptorInfoFlags, u32>);

impl InterceptorInfoFlags {
    #[inline]
    pub unsafe fn named(self) -> bool { self.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_named(self, value: bool) -> Self {
        self.with::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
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
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().access_check_info_map());
        self.callback.construct_from_read_only::<_, TaggedUnionForeign>(witness.roots().undefined_value());
        self.named_interceptor.construct::<TaggedObject>(Smi::zero());
        self.indexed_interceptor.construct::<TaggedObject>(Smi::zero());
        self.data.construct_from_read_only_2(witness.roots().undefined_value());
    }

    #[inline]
    pub unsafe fn callback(&self) -> TaggedUnionForeign { self.callback.load_3() }

    #[inline]
    pub unsafe fn set_callback(&self, value: TaggedUnionForeign, mode: WriteBarrierMode) {
        self.callback.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn named_interceptor(&self) -> TaggedUnionInterceptorInfo { self.named_interceptor.load_3() }

    #[inline]
    pub unsafe fn set_named_interceptor(&self, value: TaggedUnionInterceptorInfo, mode: WriteBarrierMode) {
        self.named_interceptor.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn indexed_interceptor(&self) -> TaggedUnionInterceptorInfo { self.indexed_interceptor.load_3() }

    #[inline]
    pub unsafe fn set_indexed_interceptor(&self, value: TaggedUnionInterceptorInfo, mode: WriteBarrierMode) {
        self.indexed_interceptor.store_heap_object_ptr_2(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn data(&self) -> TaggedObject { self.data.load_object() }

    #[inline]
    pub unsafe fn set_data(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.data.store_object(self.base.base.p(), value, mode);
    }
}

impl AccessorInfo {
    /// AccessorInfo.
    #[inline]
    pub unsafe fn data(&self) -> TaggedObject { self.data.load_object() }

    #[inline]
    pub unsafe fn set_data(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.data.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn name(&self) -> Tagged<Name> { self.name.load() }

    #[inline]
    pub unsafe fn set_name(&self, value: Tagged<Name>, mode: WriteBarrierMode) {
        self.name.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> AccessorInfoFlags { self.flags }

    #[inline]
    pub unsafe fn set_flags(&self, value: AccessorInfoFlags) { self.m().flags = value; }
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn set_data(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.data.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> InterceptorInfoFlags { self.flags }

    #[inline]
    pub unsafe fn set_flags(&self, value: InterceptorInfoFlags) { self.m().flags = value; }
}

impl AccessorInfo {
    /// C function pointer that can be called from native code.
    #[inline]
    pub unsafe fn getter(&self, isolate: IsolateForSandbox) -> usize {
        let value = self.getter_raw(isolate);
        if value == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(value)
    }

    #[inline]
    pub unsafe fn getter_raw(&self, isolate: IsolateForSandbox) -> usize {
        self.read_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(offset_of!(Self, getter), isolate)
    }

    #[inline]
    pub unsafe fn init_getter(&self, isolate: IsolateForSandbox, initial_value: usize) {
        self.init_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(
            offset_of!(Self, getter),
            isolate,
            initial_value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.init_getter_redirection(isolate);
    }

    #[inline]
    pub unsafe fn init_getter_redirection(&self, isolate: IsolateForSandbox) {
        let mut value = self.getter_raw(isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::redirect(value, ExternalReferenceType::DIRECT_GETTER_CALL);
        self.write_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(offset_of!(Self, getter), isolate, value);
    }

    #[inline]
    pub unsafe fn remove_getter_redirection(&self, isolate: IsolateForSandbox) {
        let mut value = self.getter_raw(isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::unwrap_redirection(value);
        self.write_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(offset_of!(Self, getter), isolate, value);
    }

    #[inline]
    pub unsafe fn set_getter(&self, isolate: IsolateForSandbox, value: usize) {
        self.write_external_pointer_field::<{ ACCESSOR_INFO_GETTER_TAG }>(offset_of!(Self, getter), isolate, value);
        self.init_getter_redirection(isolate);
    }

    /// The field contains the address of the C function.
    #[inline]
    pub unsafe fn init_setter(&self, isolate: IsolateForSandbox, initial_value: usize) {
        let the_value = Ptr::new(initial_value as *mut SetSetterC2440_2).raw() as usize;
        self.init_external_pointer_field::<{ ACCESSOR_INFO_SETTER_TAG }>(
            offset_of!(Self, setter),
            isolate,
            the_value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_setter(&self, isolate: IsolateForSandbox, value: usize) {
        let the_value = Ptr::new(value as *mut SetSetterC2440).raw() as usize;
        self.write_external_pointer_field::<{ ACCESSOR_INFO_SETTER_TAG }>(offset_of!(Self, setter), isolate, the_value);
    }

    #[inline]
    pub unsafe fn setter(&self, isolate: IsolateForSandbox) -> usize {
        let result =
            self.read_external_pointer_field::<{ ACCESSOR_INFO_SETTER_TAG }>(offset_of!(Self, setter), isolate);
        Ptr::new(result as *mut SetSetterC2440_3).raw() as usize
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
    pub unsafe fn has_getter(&self, isolate: Ptr<Isolate>) -> bool {
        self.getter(IsolateForSandbox::from_isolate(isolate)) != NULL_ADDRESS
    }

    #[inline]
    pub unsafe fn has_setter(&self, isolate: Ptr<Isolate>) -> bool {
        self.setter(IsolateForSandbox::from_isolate(isolate)) != NULL_ADDRESS
    }

    #[inline]
    pub unsafe fn replace_on_access(&self) -> bool {
        self.flags().get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_replace_on_access(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_sloppy(&self) -> bool {
        self.flags().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_sloppy(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn getter_side_effect_type(&self) -> SideEffectType {
        self.flags().get::<SideEffectType, 2, 2, { <BitField<SideEffectType, 2, 2>>::MASK_SIDE_EFFECT_TYPE }, { BIT_FIELD_SHIFT_2 }, 0>()
    }

    #[inline]
    pub unsafe fn set_getter_side_effect_type(&self, value: SideEffectType) {
        self.set_flags(self.flags().with::<SideEffectType, 2, 2, { <BitField<SideEffectType, 2, 2>>::MASK_SIDE_EFFECT_TYPE }, 0, { BIT_FIELD_SHIFT_2 }, 0, 0>(value));
    }

    #[inline]
    pub unsafe fn setter_side_effect_type(&self) -> SideEffectType { self.flags().setter_side_effect_type() }

    #[inline]
    pub unsafe fn set_setter_side_effect_type(&self, value: SideEffectType) {
        // We do not support describing setters as having no side effect, since
        // calling set accessors must go through a store bytecode. Store bytecodes
        // support checking receivers for temporary objects, but still expect
        // the receiver to be written to.
        let _cmp = !matches!(value, SideEffectType::HasNoSideEffect);
        rt::check!(_cmp, v8_fatal, c"value != SideEffectType::kHasNoSideEffect");
        self.set_flags(self.flags().with_setter_side_effect_type(value));
    }

    /// The property attributes used when an API object template is instantiated
    /// for the first time. Changing of this value afterwards does not affect
    /// the actual attributes of a property.
    #[inline]
    pub unsafe fn initial_property_attributes(&self) -> PropertyAttributes {
        self.flags().get::<PropertyAttributes, 6, 3, { BitField::<u32, 6, 3, u32>::MASK_PROPERTY_ATTRIBUTES }, { BIT_FIELD_SHIFT_6 }, 0>()
    }

    #[inline]
    pub unsafe fn set_initial_property_attributes(&self, value: PropertyAttributes) {
        self.set_flags(self.flags().with_property_attributes(value));
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(&self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        self.remove_getter_redirection(isolate);
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(&self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        self.init_getter_redirection(isolate);
    }

    #[inline]
    pub unsafe fn clear_padding(&self) {
        if Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET == 0 {
            return;
        }
        fill_n_u8(
            Ptr::new(self.address().wrapping_add(Self::OPTIONAL_PADDING_OFFSET as usize) as *mut u8),
            Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET,
            Ptr::to(&mut 0),
        );
    }
}

impl InterceptorInfo {
    /// Convenient predicates without named/indexed prefix.
    #[inline]
    pub unsafe fn has_getter(&self) -> bool { self.has_named_getter() }

    #[inline]
    pub unsafe fn has_setter(&self) -> bool { self.has_named_setter() }

    #[inline]
    pub unsafe fn has_query(&self) -> bool { self.has_named_query() }

    #[inline]
    pub unsafe fn has_descriptor(&self) -> bool { self.has_named_descriptor() }

    #[inline]
    pub unsafe fn has_deleter(&self) -> bool { self.has_named_deleter() }

    #[inline]
    pub unsafe fn has_definer(&self) -> bool { self.has_named_definer() }

    #[inline]
    pub unsafe fn has_enumerator(&self) -> bool { self.has_named_enumerator() }

    #[inline]
    pub unsafe fn has_index_of(&self) -> bool { self.has_indexed_index_of() }

    /// Accessor callbacks for named interceptors.
    #[inline]
    pub unsafe fn has_named_getter(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, getter))
    }

    #[inline]
    pub unsafe fn init_named_getter(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, getter));
    }

    #[inline]
    pub unsafe fn init_named_getter_redirection(&self, isolate: IsolateForSandbox) {
        let mut value = self.named_getter_raw(isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::redirect(value, ExternalReferenceType::DIRECT_GETTER_CALL);
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            offset_of!(Self, getter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn named_getter(&self, isolate: IsolateForSandbox) -> usize {
        let result = self.named_getter_raw(isolate);
        if result == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(result)
    }

    #[inline]
    pub unsafe fn named_getter_raw(&self, isolate: IsolateForSandbox) -> usize {
        self.read_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            offset_of!(Self, getter),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn remove_named_getter_redirection(&self, isolate: IsolateForSandbox) {
        let mut value = self.named_getter_raw(isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::unwrap_redirection(value);
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            offset_of!(Self, getter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_getter(&self, isolate: IsolateForSandbox, value: usize) {
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_GETTER_CALLBACK_TAG }>(
            offset_of!(Self, getter),
            isolate,
            value,
        );
        self.init_named_getter_redirection(isolate);
    }

    #[inline]
    pub unsafe fn has_named_setter(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, setter))
    }

    #[inline]
    pub unsafe fn init_named_setter(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, setter));
    }

    #[inline]
    pub unsafe fn init_named_setter_redirection(&self, isolate: IsolateForSandbox) {
        let mut value = self.named_setter_raw(isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::redirect(value, ExternalReferenceType::DIRECT_SETTER_CALL);
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            offset_of!(Self, setter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn named_setter(&self, isolate: IsolateForSandbox) -> usize {
        let result = self.named_setter_raw(isolate);
        if result == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(result)
    }

    #[inline]
    pub unsafe fn named_setter_raw(&self, isolate: IsolateForSandbox) -> usize {
        self.read_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            offset_of!(Self, setter),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn remove_named_setter_redirection(&self, isolate: IsolateForSandbox) {
        let mut value = self.named_setter_raw(isolate);
        if value == NULL_ADDRESS {
            return;
        }
        value = ExternalReference::unwrap_redirection(value);
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            offset_of!(Self, setter),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_setter(&self, isolate: IsolateForSandbox, value: usize) {
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_SETTER_CALLBACK_TAG }>(
            offset_of!(Self, setter),
            isolate,
            value,
        );
        self.init_named_setter_redirection(isolate);
    }

    #[inline]
    pub unsafe fn has_named_query(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, query))
    }

    #[inline]
    pub unsafe fn init_named_query(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, query));
    }

    #[inline]
    pub unsafe fn named_query(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(self.is_named());
        let result = self.read_external_pointer_field_2::<61>(offset_of!(Self, query), isolate);
        Ptr::new(result as *mut SetNamedQueryC2440_2).raw() as usize
    }

    #[inline]
    pub unsafe fn set_named_query(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut SetNamedQueryC2440).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_QUERY_CALLBACK_TAG }>(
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
    pub unsafe fn has_named_descriptor(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, descriptor))
    }

    #[inline]
    pub unsafe fn init_named_descriptor(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, descriptor));
    }

    #[inline]
    pub unsafe fn named_descriptor(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(self.is_named());
        let result = self.read_external_pointer_field::<{ API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
            offset_of!(Self, descriptor),
            isolate,
        );
        Ptr::new(result as *mut NamedDescriptorC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_named_descriptor(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut NamedDescriptorC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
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
    pub unsafe fn has_named_deleter(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, deleter))
    }

    #[inline]
    pub unsafe fn init_named_deleter(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, deleter));
    }

    #[inline]
    pub unsafe fn named_deleter(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(self.is_named());
        let result = self.read_external_pointer_field::<{ API_NAMED_PROPERTY_DELETER_CALLBACK_TAG }>(
            offset_of!(Self, deleter),
            isolate,
        );
        Ptr::new(result as *mut NamedDeleterC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_named_deleter(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut NamedDeleterC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_DELETER_CALLBACK_TAG }>(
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
    pub unsafe fn has_named_enumerator(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, enumerator))
    }

    #[inline]
    pub unsafe fn init_named_enumerator(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, enumerator));
    }

    #[inline]
    pub unsafe fn named_enumerator(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(self.is_named());
        let result = self.read_external_pointer_field::<{ API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
            offset_of!(Self, enumerator),
            isolate,
        );
        Ptr::new(result as *mut NamedEnumeratorC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_named_enumerator(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut NamedEnumeratorC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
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
    pub unsafe fn has_named_definer(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, definer))
    }

    #[inline]
    pub unsafe fn init_named_definer(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, definer));
    }

    #[inline]
    pub unsafe fn named_definer(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(self.is_named());
        let result = self.read_external_pointer_field::<{ API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG }>(
            offset_of!(Self, definer),
            isolate,
        );
        Ptr::new(result as *mut SetNamedDefinerC2440_2).raw() as usize
    }

    #[inline]
    pub unsafe fn set_named_definer(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut SetNamedDefinerC2440).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_getter(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG }>(
            offset_of!(Self, getter),
            isolate,
        );
        Ptr::new(result as *mut IndexedGetterC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_getter(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedGetterC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_setter(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG }>(
            offset_of!(Self, setter),
            isolate,
        );
        Ptr::new(result as *mut IndexedSetterC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_setter(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedSetterC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_query(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG }>(
            offset_of!(Self, query),
            isolate,
        );
        Ptr::new(result as *mut SetIndexedQueryC2440_2).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_query(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut SetIndexedQueryC2440).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_descriptor(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
            offset_of!(Self, descriptor),
            isolate,
        );
        Ptr::new(result as *mut SetIndexedDescriptorC2440_2).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_descriptor(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut SetIndexedDescriptorC2440).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_deleter(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG }>(
            offset_of!(Self, deleter),
            isolate,
        );
        Ptr::new(result as *mut IndexedDeleterC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_deleter(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedDeleterC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_enumerator(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
            offset_of!(Self, enumerator),
            isolate,
        );
        Ptr::new(result as *mut IndexedEnumeratorC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_enumerator(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedEnumeratorC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG }>(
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
    pub unsafe fn indexed_definer(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG }>(
            offset_of!(Self, definer),
            isolate,
        );
        Ptr::new(result as *mut IndexedDefinerC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn set_indexed_definer(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedDefinerC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG }>(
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
    pub unsafe fn has_indexed_index_of(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, index_of))
    }

    #[inline]
    pub unsafe fn indexed_index_of(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field::<{ API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG }>(
            offset_of!(Self, index_of),
            isolate,
        );
        Ptr::new(result as *mut IndexedIndexOfC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn init_indexed_index_of(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, index_of));
    }

    #[inline]
    pub unsafe fn set_indexed_index_of(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedIndexOfC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG }>(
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
    pub unsafe fn has_indexed_iterable_to_list(&self) -> bool {
        self.is_lazily_initialized_external_pointer_field_initialized(offset_of!(Self, iterable_to_list))
    }

    #[inline]
    pub unsafe fn indexed_iterable_to_list(&self, isolate: IsolateForSandbox) -> usize {
        rt::dcheck!(!self.is_named());
        let result = self.read_external_pointer_field_2::<76>(offset_of!(Self, iterable_to_list), isolate);
        Ptr::new(result as *mut IndexedIterableToListC2440).raw() as usize
    }

    #[inline]
    pub unsafe fn init_indexed_iterable_to_list(&self) {
        self.setup_lazily_initialized_external_pointer_field(offset_of!(Self, iterable_to_list));
    }

    #[inline]
    pub unsafe fn set_indexed_iterable_to_list(&self, isolate: IsolateForSandbox, value: usize) {
        rt::dcheck!(!self.is_named() && value != NULL_ADDRESS);
        let the_value = Ptr::new(value as *mut IndexedIterableToListC2440_2).raw() as usize;
        self.write_lazily_initialized_external_pointer_field::<{ API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG }>(
            offset_of!(Self, iterable_to_list),
            isolate,
            the_value,
        );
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
    pub unsafe fn can_intercept_symbols(&self) -> bool {
        self.flags().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_can_intercept_symbols(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn non_masking(&self) -> bool {
        self.flags().get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_non_masking(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_named(&self) -> bool { self.flags().named() }

    #[inline]
    pub unsafe fn has_no_side_effect(&self) -> bool {
        self.flags().get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_no_side_effect(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn has_dont_delete_property(&self) -> bool {
        self.flags().get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_dont_delete_property(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(&self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        if self.is_named() {
            self.remove_named_getter_redirection(isolate);
            self.remove_named_setter_redirection(isolate);
        }
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(&self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        if self.is_named() {
            self.init_named_getter_redirection(isolate);
            self.init_named_setter_redirection(isolate);
        }
    }

    #[inline]
    pub unsafe fn clear_padding(&self) {
        if Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET == 0 {
            return;
        }
        fill_n_u8(
            Ptr::new(self.address().wrapping_add(Self::OPTIONAL_PADDING_OFFSET as usize) as *mut u8),
            Self::OPTIONAL_PADDING_OFFSET_END + 1 - Self::OPTIONAL_PADDING_OFFSET,
            Ptr::to(&mut 0),
        );
    }
}

/// Returns holder object suitable for Api callbacks - in case the holder is
/// JSGlobalObject returns respective JSGlobalProxy.
#[inline]
pub unsafe fn get_holder_for_api(holder: Tagged<JSObject>) -> Tagged<JSObject> {
    let mut global_object = <Tagged<JSGlobalObject>>::new();
    if try_cast_tagged::<JSGlobalObject, _, _, _, CastTraitsJSGlobalObject, _>(holder, global_object.p()) {
        let global_proxy = global_object.global_proxy_for_api();
        // DCHECK(!global_proxy->is_detached_from(global_object));
        return Tagged::from_tagged(global_proxy);
    }
    cast::<JSObject, JSObject, _, _>(holder)
}
