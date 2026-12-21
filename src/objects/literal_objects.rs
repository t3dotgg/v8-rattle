// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/literal-objects-inl.h, src/objects/literal-objects.cc, src/objects/literal-objects.h

use std::marker::PhantomData;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::ast::{ClassLiteral, ClassLiteralPropertyKind};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::logging::{check_eq_5, check_le, unreachable};
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, MinimumCapacity, RELEASE_STORE, ReleaseStoreTag, TAGGED_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, direct_handle_tagged_local_isolate, handle,
    handle_local_isolate, indirect_handle_with_isolate, indirect_handle_with_isolate_local_isolate,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, HAS_DETAILS,
    IS_ORDERED_DICTIONARY_TYPE, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryBaseShape,
    NumberDictionaryShape,
};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_string};
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::{Allocate, DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, MAX_CAPACITY, New};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_accessor_info, is_accessor_pair};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{AccessorComponent, AsHandle, Brief, Make, Object, WriteBarrierMode, print_brief};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, MAX_NUMBER_OF_DESCRIPTORS, PropertyAttributes, PropertyCellType, PropertyDetails,
    PropertyKind, READ_ONLY,
};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Struct};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionInternalizedString};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union3;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeSharedClosureInfo {
    pub base: Struct,
    pub boilerplate_description: TaggedMember<ObjectBoilerplateDescription>,
    pub closure_feedback_cell_array: TaggedMember<ClosureFeedbackCellArray>,
    pub context: TaggedMember<Context>,
}

rt::derives!(PrototypeSharedClosureInfo, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescription {
    pub base: TaggedArrayBase<ObjectBoilerplateDescription, Object>,
    /// length / optional_padding live in FixedArrayBase.
    pub backing_store_size: TaggedMember<Smi>,
    pub flags: TaggedMember<Smi>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(ObjectBoilerplateDescription, base: TaggedArrayBase<ObjectBoilerplateDescription, Object>);

impl ObjectBoilerplateDescription {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ObjectBoilerplateDescriptionMap;

    pub const ELEMENTS_PER_ENTRY: i32 = 2;

    #[inline]
    pub unsafe fn name_index(i: i32) -> i32 { i.wrapping_mul(Self::ELEMENTS_PER_ENTRY) }

    #[inline]
    pub unsafe fn value_index(i: i32) -> i32 { i.wrapping_mul(Self::ELEMENTS_PER_ENTRY).wrapping_add(1) }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ObjectBoilerplateDescription as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBoilerplateDescription {
    pub base: Struct,
    pub flags: TaggedMember<Smi>,
    pub constant_elements: TaggedMember<FixedArrayBase>,
}

rt::derives!(ArrayBoilerplateDescription, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBoilerplateDescription {
    pub base: Struct,
    pub data: TrustedPointerMember<RegExpData>,
    pub flags: TaggedMember<Smi>,
}

rt::derives!(RegExpBoilerplateDescription, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBoilerplate {
    pub base: Struct,
    pub arguments_count: TaggedMember<Smi>,
    pub static_properties_template: TaggedMember<Object>,
    pub static_elements_template: TaggedMember<Object>,
    pub static_computed_properties: TaggedMember<FixedArray>,
    pub instance_properties_template: TaggedMember<Object>,
    pub instance_elements_template: TaggedMember<Object>,
    pub instance_computed_properties: TaggedMember<FixedArray>,
}

rt::derives!(ClassBoilerplate, base: Struct);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassBoilerplateValueKind {
    Data,
    Getter,
    Setter,
    AutoAccessor,
}

pub type DefineClassArgumentsIndices = u32;
impl ClassBoilerplate {
    pub const CONSTRUCTOR_ARGUMENT_INDEX: DefineClassArgumentsIndices = 1;
    pub const PROTOTYPE_ARGUMENT_INDEX: DefineClassArgumentsIndices = 2;
    /// The index of a first dynamic argument passed to Runtime::DefineClass
    /// function. The dynamic arguments are consist of method closures and
    /// computed property names.
    pub const FIRST_DYNAMIC_ARGUMENT_INDEX: DefineClassArgumentsIndices = 3;
}

impl ClassBoilerplateValueKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::AutoAccessor as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ClassBoilerplate {
    pub const MINIMUM_CLASS_PROPERTIES_COUNT: i32 = 6;

    pub const MINIMUM_PROTOTYPE_PROPERTIES_COUNT: i32 = 1;
}

impl ObjectBoilerplateDescription {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    //
    // ObjectBoilerplateDescription

    #[inline]
    pub unsafe fn make<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        boilerplate: u32,
        backing_store_size: u32,
        allocation: AllocationType,
    ) -> Handle_2<Self>
    where
        TaggedArrayBase<Self, Object>: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
        ReadOnlyRoots: New<IsolateT>,
    {
        let capacity = boilerplate.wrapping_mul(Self::ELEMENTS_PER_ENTRY as u32);
        check_le!(capacity, c"capacity <= kMaxCapacity");
        // Note we explicitly do NOT canonicalize to the
        // empty_object_boilerplate_description here since `flags` may be modified
        // even on empty descriptions.

        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result =
            cast::<Self, Self, _, Handle_2<Self>>(<TaggedArrayBase<Self, Object> as Allocate<
                IsolateT,
                Self,
                { Self::MAP_ROOT_INDEX as u16 },
            >>::allocate(
                isolate, capacity, no_gc.p(), allocation, AllocationHint::new()
            ));
        result.set_flags(0);
        result.set_backing_store_size(backing_store_size as i32);
        memset_tagged_slot_base(
            result.deref().raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(<ReadOnlyRoots as New<IsolateT>>::new(isolate).undefined_value()),
            capacity as usize,
        );
        result
    }

    /// Number of boilerplate properties and properties with computed names.
    #[inline]
    pub unsafe fn backing_store_size(&self) -> i32 { self.backing_store_size.load_smi().value() }

    #[inline]
    pub unsafe fn set_backing_store_size(&self, value: i32) {
        self.backing_store_size.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// ObjectLiteral::Flags for nested object literals.
    #[inline]
    pub unsafe fn flags(&self) -> i32 { self.flags.load_smi().value() }

    #[inline]
    pub unsafe fn set_flags(&self, value: i32) {
        self.flags.store_smi(self.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn name(&self, index: i32) -> TaggedUnionInternalizedString {
        cast::<Union3<Smi, InternalizedString, HeapNumber>, Object, _, _>(self.get(Self::name_index(index) as u32))
    }

    #[inline]
    pub unsafe fn value(&self, index: i32) -> TaggedObject { self.get(Self::value_index(index) as u32) }

    #[inline]
    pub unsafe fn set_key_value(&self, index: i32, key: TaggedUnionInternalizedString, value: TaggedObject) {
        rt::dcheck!((index as u32 as i128) < self.boilerplate_properties_count() as i128);
        self.set_value(Self::name_index(index) as u32, key.base, DEFAULT_MODE);
        self.set_value(Self::value_index(index) as u32, value, DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn set_value_(&self, index: i32, value: TaggedObject) {
        rt::dcheck!((index as u32 as i128) < self.boilerplate_properties_count() as i128);
        self.set_value(Self::value_index(index) as u32, value, DEFAULT_MODE);
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn boilerplate_properties_count(&self) -> i32 {
        let cap = *Ptr::to(&mut self.capacity()).value_move();
        rt::dcheck!(0 == cap % Self::ELEMENTS_PER_ENTRY as u32);
        (cap / Self::ELEMENTS_PER_ENTRY as u32) as i32
    }
}

impl ClassBoilerplate {
    //
    // ClassBoilerplate

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        arguments_count: i32,
        static_properties_template: TaggedObject,
        static_elements_template: TaggedObject,
        static_computed_properties: Tagged<FixedArray>,
        instance_properties_template: TaggedObject,
        instance_elements_template: TaggedObject,
        instance_computed_properties: Tagged<FixedArray>,
    ) {
        Struct::construct(self, witness.roots().class_boilerplate_map());
        self.arguments_count.construct_from_smi(Smi::from_int(arguments_count));
        self.static_properties_template.construct_with_witness(witness, static_properties_template);
        self.static_elements_template.construct_with_witness(witness, static_elements_template);
        self.static_computed_properties.construct_with_witness(witness, static_computed_properties);
        self.instance_properties_template.construct_with_witness(witness, instance_properties_template);
        self.instance_elements_template.construct_with_witness(witness, instance_elements_template);
        self.instance_computed_properties.construct_with_witness(witness, instance_computed_properties);
    }

    #[inline]
    pub unsafe fn static_properties_template(&self) -> TaggedObject { self.static_properties_template.load_object() }

    #[inline]
    pub unsafe fn static_elements_template(&self) -> TaggedObject { self.static_elements_template.load_object() }

    #[inline]
    pub unsafe fn static_computed_properties(&self) -> Tagged<FixedArray> { self.static_computed_properties.load() }

    #[inline]
    pub unsafe fn instance_properties_template(&self) -> TaggedObject {
        self.instance_properties_template.load_object()
    }

    #[inline]
    pub unsafe fn instance_elements_template(&self) -> TaggedObject { self.instance_elements_template.load_object() }

    #[inline]
    pub unsafe fn instance_computed_properties(&self) -> Tagged<FixedArray> { self.instance_computed_properties.load() }
}

impl ArrayBoilerplateDescription {
    //
    // ArrayBoilerplateDescription

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        elements_kind: ElementsKind,
        constant_values: Tagged<FixedArrayBase>,
    ) {
        Struct::construct(self, witness.roots().array_boilerplate_description_map());
        self.flags.construct_from_smi(Smi::from_int(elements_kind as i32));
        self.constant_elements.construct_with_witness(witness, constant_values);
    }

    #[inline]
    pub unsafe fn flags(&self) -> TaggedSmi { self.flags.load_smi() }

    #[inline]
    pub unsafe fn constant_elements(&self) -> Tagged<FixedArrayBase> { self.constant_elements.load() }

    #[inline]
    pub unsafe fn elements_kind(&self) -> ElementsKind { ElementsKind::from_raw(self.flags().value() as u8) }
}

impl RegExpBoilerplateDescription {
    //
    // RegExpBoilerplateDescription

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, data: Tagged<RegExpData>, flags: TaggedSmi) {
        Struct::construct(self, witness.roots().regexp_boilerplate_description_map());
        self.data.construct::<16>(witness, data);
        self.flags.construct_from_smi(flags);
    }

    #[inline]
    pub unsafe fn data(&self, isolate: IsolateForSandbox) -> Tagged<RegExpData> { self.data.load::<16>(isolate) }

    #[inline]
    pub unsafe fn flags(&self) -> i32 { self.flags.load_smi().value() }
}

impl PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        boilerplate_description: Tagged<ObjectBoilerplateDescription>,
        closure_feedback_cell_array: Tagged<ClosureFeedbackCellArray>,
        context: Tagged<Context>,
    ) {
        Struct::construct(self, witness.roots().prototype_shared_closure_info_map());
        self.boilerplate_description.construct_with_witness(witness, boilerplate_description);
        self.closure_feedback_cell_array.construct_with_witness(witness, closure_feedback_cell_array);
        self.context.construct_with_witness(witness, context);
    }

    #[inline]
    pub unsafe fn boilerplate_description(&self) -> Tagged<ObjectBoilerplateDescription> {
        self.boilerplate_description.load()
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(&self) -> Tagged<ClosureFeedbackCellArray> {
        self.closure_feedback_cell_array.load()
    }

    #[inline]
    pub unsafe fn context(&self) -> Tagged<Context> { self.context.load() }
}

/// The enumeration order index in the property details is unused if they are
/// stored in a SwissNameDictionary or NumberDictionary (because they handle
/// property ordering differently). We then use this dummy value instead.
pub const DUMMY_ENUMERATION_INDEX: i32 = 0;

#[inline]
pub unsafe fn encode_computed_entry(value_kind: ClassBoilerplateValueKind, key_index: u32) -> i32 {
    let flags = (<BitField<ClassBoilerplateValueKind, 0, 2>>::encode(value_kind)
        | BitField::<u32, 2, 29, u32>::encode::<{ BitField::<u32, 2, 29, u32>::MAX }, { BIT_FIELD_SHIFT_2 }>(key_index))
        as i32;
    flags
}

pub unsafe fn set_accessor_placeholder_indices(
    pair: Tagged<AccessorPair>,
    value_kind: ClassBoilerplateValueKind,
    index: TaggedSmi,
) {
    match value_kind {
        ClassBoilerplateValueKind::Getter => {
            pair.set_getter(TaggedObject::from_tagged_impl(index.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        ClassBoilerplateValueKind::Setter => {
            pair.set_setter(TaggedObject::from_tagged_impl(index.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        ClassBoilerplateValueKind::AutoAccessor => {
            // Auto-accessor set the pair of consecutive indices in a single call.
            pair.set_getter(TaggedObject::from_tagged_impl(index.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            pair.set_setter(
                TaggedObject::from_tagged_impl(
                    Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(index.base)).wrapping_add(1)).base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        _ => {
            unreachable!();
        }
    }
}

pub unsafe fn set_accessor_placeholder_indices_with_tag(
    pair: Tagged<AccessorPair>,
    value_kind: ClassBoilerplateValueKind,
    index: TaggedSmi,
    tag: ReleaseStoreTag,
) {
    match value_kind {
        ClassBoilerplateValueKind::Getter => {
            pair.set_getter_release_store_tag(
                TaggedObject::from_tagged_impl(index.base),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplateValueKind::Setter => {
            pair.set_setter_release_store_tag(
                TaggedObject::from_tagged_impl(index.base),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplateValueKind::AutoAccessor => {
            // Auto-accessor set the pair of consecutive indices in a single call.
            pair.set_getter_release_store_tag(
                TaggedObject::from_tagged_impl(index.base),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            pair.set_setter_release_store_tag(
                TaggedObject::from_tagged_impl(
                    Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(index.base)).wrapping_add(1)).base,
                ),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        _ => {
            unreachable!();
        }
    }
}

pub unsafe fn add_to_descriptor_array_template_isolate(
    isolate: Ptr<Isolate>,
    descriptor_array_template: DirectHandle<DescriptorArray>,
    name: DirectHandle<Name>,
    value_kind: ClassBoilerplateValueKind,
    value: DirectHandle<Object, Handle<Object>>,
) {
    let entry =
        descriptor_array_template.search(name.deref(), descriptor_array_template.number_of_descriptors() as i32, false);
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        rt::local!(d = Descriptor::construct());
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            *d.m() = Descriptor::data_constant(name, value, DONT_ENUM);
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
            set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Object, _, _>(value.deref_object()));
            *d.m() = Descriptor::accessor_constant(
                name,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair),
                DONT_ENUM,
            );
        }
        descriptor_array_template.append(d);
    } else {
        // Entry found, update it.

        let sorted_index = descriptor_array_template.get_details(entry).pointer();
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            let mut d = Descriptor::data_constant(name, value, DONT_ENUM);
            d.set_sorted_key_index(sorted_index);
            descriptor_array_template.set(entry, d.p());
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let raw_accessor = descriptor_array_template.get_strong_value(entry);
            let pair: Tagged<AccessorPair> = if is_accessor_pair(raw_accessor) {
                cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(raw_accessor)
            } else {
                let new_pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                let mut d = Descriptor::accessor_constant(
                    name,
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(new_pair),
                    DONT_ENUM,
                );
                d.set_sorted_key_index(sorted_index);
                descriptor_array_template.set(entry, d.p());
                new_pair.deref()
            };
            set_accessor_placeholder_indices_with_tag(
                pair,
                value_kind,
                cast::<Smi, Object, _, _>(value.deref_object()),
                RELEASE_STORE,
            );
        }
    }
}

pub unsafe fn add_to_descriptor_array_template_local_isolate(
    isolate: Ptr<LocalIsolate>,
    descriptor_array_template: DirectHandle<DescriptorArray>,
    name: DirectHandle<Name>,
    value_kind: ClassBoilerplateValueKind,
    value: DirectHandle<Object, Handle<Object>>,
) {
    let entry =
        descriptor_array_template.search(name.deref(), descriptor_array_template.number_of_descriptors() as i32, false);
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        rt::local!(d = Descriptor::construct());
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            *d.m() = Descriptor::data_constant(name, value, DONT_ENUM);
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
            set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Object, _, _>(value.deref_object()));
            *d.m() = Descriptor::accessor_constant(
                name,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair),
                DONT_ENUM,
            );
        }
        descriptor_array_template.append(d);
    } else {
        // Entry found, update it.

        let sorted_index = descriptor_array_template.get_details(entry).pointer();
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            let mut d = Descriptor::data_constant(name, value, DONT_ENUM);
            d.set_sorted_key_index(sorted_index);
            descriptor_array_template.set(entry, d.p());
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let raw_accessor = descriptor_array_template.get_strong_value(entry);
            let pair: Tagged<AccessorPair> = if is_accessor_pair(raw_accessor) {
                cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(raw_accessor)
            } else {
                let new_pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                let mut d = Descriptor::accessor_constant(
                    name,
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(new_pair),
                    DONT_ENUM,
                );
                d.set_sorted_key_index(sorted_index);
                descriptor_array_template.set(entry, d.p());
                new_pair.deref()
            };
            set_accessor_placeholder_indices_with_tag(
                pair,
                value_kind,
                cast::<Smi, Object, _, _>(value.deref_object()),
                RELEASE_STORE,
            );
        }
    }
}

rt::forward!(Ptr<Isolate> as AddToDescriptorArrayTemplate: add_to_descriptor_array_template(isolate: Self, descriptor_array_template: DirectHandle<DescriptorArray>, name: DirectHandle<Name>, value_kind: ClassBoilerplateValueKind, value: DirectHandle<Object, Handle<Object>>) = add_to_descriptor_array_template_isolate);
rt::forward!(Ptr<LocalIsolate> as AddToDescriptorArrayTemplate: add_to_descriptor_array_template(isolate: Self, descriptor_array_template: DirectHandle<DescriptorArray>, name: DirectHandle<Name>, value_kind: ClassBoilerplateValueKind, value: DirectHandle<Object, Handle<Object>>) = add_to_descriptor_array_template_local_isolate);

pub unsafe fn dictionary_add_no_update_next_enumeration_index_isolate<IsolateT: Copy, const N: u32>(
    isolate: Ptr<IsolateT>,
    mut dictionary: Handle_2<NameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object, Handle<Object>>,
    details: PropertyDetails,
    entry_out: Ptr<InternalIndex>,
) -> Handle_2<NameDictionary>
where
    ReadOnlyRoots: New<IsolateT>,
    HashTable<NameDictionary, NameDictionaryShape>: Make<IsolateT, NameDictionary, N>,
    BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
{
    dictionary =
        BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_no_update_next_enumeration_index::<_, _, N>(
            isolate, dictionary, name, value, details, entry_out,
        );
    if name.is_interesting(isolate) {
        dictionary.set_may_have_interesting_properties(true);
    }
    dictionary
}

pub unsafe fn dictionary_add_no_update_next_enumeration_index(
    isolate: Ptr<Isolate>,
    dictionary: Handle_2<SwissNameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object, Handle<Object>>,
    details: PropertyDetails,
) -> Handle_2<SwissNameDictionary> {
    // SwissNameDictionary does not maintain the enumeration order in property
    // details, so it's a normal Add().
    SwissNameDictionary::add_handle(isolate, dictionary, name, value, details, Ptr::null())
}

pub unsafe fn dictionary_add_no_update_next_enumeration_index_isolate_number_dictionary<IsolateT: Copy, const N: u32>(
    isolate: Ptr<IsolateT>,
    dictionary: Handle_2<NumberDictionary>,
    element: u32,
    value: DirectHandle<Object, Handle<Object>>,
    details: PropertyDetails,
    entry_out: Ptr<InternalIndex>,
) -> DirectHandle<NumberDictionary>
where
    ReadOnlyRoots: New<IsolateT>,
    HashTable<NumberDictionary, NumberDictionaryShape>: Make<IsolateT, NumberDictionary, N>,
    NumberDictionaryBaseShape: AsHandle<IsolateT, u32>,
{
    // NumberDictionary does not maintain the enumeration order, so it's
    // a normal Add().
    DirectHandle::from_handle(Dictionary::<NumberDictionary, NumberDictionaryShape>::add::<
        IsolateT,
        u32,
        NumberDictionaryBaseShape,
        N,
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        { NumberDictionary::ENTRY_VALUE_INDEX },
        { HAS_DETAILS },
        BaseDictionaryShape<u32>,
        NumberDictionaryShape,
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        { NumberDictionary::ENTRY_DETAILS_INDEX },
    >(isolate, dictionary, element, value, details, entry_out))
}

pub unsafe fn dictionary_update_max_number_key(dictionary: DirectHandle<NumberDictionary>, element: u32) {
    dictionary.update_max_number_key(element, DirectHandle::new());
    dictionary.set_requires_slow_elements();
}

#[inline]
pub unsafe fn compute_enumeration_index(value_index: i32) -> i32 {
    // We "shift" value indices to ensure that the enumeration index for the value
    // will not overlap with minimum properties set for both class and prototype
    // objects.
    value_index.wrapping_add(
        ClassBoilerplate::MINIMUM_CLASS_PROPERTIES_COUNT.max(ClassBoilerplate::MINIMUM_PROTOTYPE_PROPERTIES_COUNT),
    )
}

pub const ACCESSOR_NOT_DEFINED: i32 = -1;

#[inline]
pub unsafe fn get_existing_value_index(value: TaggedObject) -> i32 {
    if is_smi_object(value) { Smi::to_int(value) } else { ACCESSOR_NOT_DEFINED }
}

pub unsafe fn add_to_dictionary_template_name_dictionary_isolate(
    isolate: Ptr<Isolate>,
    dictionary: Handle_2<NameDictionary>,
    key: Handle_2<Name>,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) {
    let mut entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_handle(key));
    let is_elements_dictionary = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let mut details = PropertyDetails::with_kind_and_constness(
            if !matches!(value_kind, ClassBoilerplateValueKind::Data) {
                PropertyKind::Accessor
            } else {
                PropertyKind::Data
            },
            DONT_ENUM,
            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
            enum_order,
        );
        let value_handle: DirectHandle<Object, Handle<Object>> =
            if matches!(value_kind, ClassBoilerplateValueKind::Data) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(value, isolate))
            } else {
                // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
                //     ClassBoilerplate::AutoAccessor);
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair)
            };
        // Add value to the dictionary without updating next enumeration index.
        let dict =
            <DirectHandle<NameDictionary>>::from_handle(dictionary_add_no_update_next_enumeration_index_isolate(
                isolate,
                dictionary,
                DirectHandle::from_handle(key),
                value_handle,
                details,
                entry.p(),
            ));
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        check_eq_5!(dict.deref(), dictionary.deref(), c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            dictionary.details_at_name_dictionary(entry).dictionary_index()
        };
        let enum_order_computed: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value = dictionary.value_at(entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(current_pair.getter());
                let existing_setter_index = get_existing_value_index(current_pair.setter());
                // At least one of the accessors must already be defined.
                // DCHECK(existing_getter_index >= 0 || existing_setter_index >= 0);
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to Data.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    current_pair.set_getter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    current_pair.set_setter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    // DCHECK(key_index < existing_getter_index || existing_getter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(key_index < existing_setter_index || existing_setter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(existing_getter_index != ACCESSOR_NOT_DEFINED || existing_setter_index != ACCESSOR_NOT_DEFINED);
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = dictionary.details_at_name_dictionary(entry);
                        details = details.set_index(enum_order_computed);
                        dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                // DCHECK(value_kind == ClassBoilerplate::Data);
                // DCHECK_IMPLIES(!is_smi(existing_value), IsAccessorInfo(existing_value));
                // DCHECK_IMPLIES(!is_smi(existing_value), Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->length_string() || Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->name_string());
                if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else {
                    // The computed value appears before the existing one. Set the
                    // existing entry's enum index to that of the computed one.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Data,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::Data) ends here
            if is_accessor_pair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let mut updated = false;
                match value_kind {
                    ClassBoilerplateValueKind::AutoAccessor => {
                        let existing_get_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_GETTER));
                        let existing_set_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        } else if existing_get_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Getter,
                                value,
                                RELEASE_STORE,
                            );
                            updated = true;
                        } else if existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Setter,
                                Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(value.base)).wrapping_add(1)),
                                RELEASE_STORE,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplateValueKind::Getter | ClassBoilerplateValueKind::Setter => {
                        let component: AccessorComponent = if matches!(value_kind, ClassBoilerplateValueKind::Getter) {
                            AccessorComponent::ACCESSOR_GETTER
                        } else {
                            AccessorComponent::ACCESSOR_SETTER
                        };
                        let existing_component_index = get_existing_value_index(current_pair.get(component));
                        if existing_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Accessor,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(pair.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_computed,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                }
            }
        }
    }
}

pub unsafe fn add_to_dictionary_template_number_dictionary_isolate(
    isolate: Ptr<Isolate>,
    dictionary: Handle_2<NumberDictionary>,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) {
    let mut entry = dictionary.find_entry::<Isolate, u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
    let is_elements_dictionary = true;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let mut details = PropertyDetails::with_kind_and_constness(
            if !matches!(value_kind, ClassBoilerplateValueKind::Data) {
                PropertyKind::Accessor
            } else {
                PropertyKind::Data
            },
            DONT_ENUM,
            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
            enum_order,
        );
        let value_handle: DirectHandle<Object, Handle<Object>> =
            if matches!(value_kind, ClassBoilerplateValueKind::Data) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(value, isolate))
            } else {
                // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
                //     ClassBoilerplate::AutoAccessor);
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair)
            };
        // Add value to the dictionary without updating next enumeration index.
        let dict = dictionary_add_no_update_next_enumeration_index_isolate_number_dictionary(
            isolate,
            dictionary,
            key,
            value_handle,
            details,
            entry.p(),
        );
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        check_eq_5!(dict.deref(), dictionary.deref(), c"*dict == *dictionary");
        dictionary_update_max_number_key(DirectHandle::from_handle(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            dictionary.details_at_number_dictionary(entry).dictionary_index()
        };
        let enum_order_computed: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value = dictionary.value_at(entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(current_pair.getter());
                let existing_setter_index = get_existing_value_index(current_pair.setter());
                // At least one of the accessors must already be defined.
                // DCHECK(existing_getter_index >= 0 || existing_setter_index >= 0);
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to Data.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    current_pair.set_getter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    current_pair.set_setter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    // DCHECK(key_index < existing_getter_index || existing_getter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(key_index < existing_setter_index || existing_setter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(existing_getter_index != ACCESSOR_NOT_DEFINED || existing_setter_index != ACCESSOR_NOT_DEFINED);
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = dictionary.details_at_number_dictionary(entry);
                        details = details.set_index(enum_order_computed);
                        dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                // DCHECK(value_kind == ClassBoilerplate::Data);
                // DCHECK_IMPLIES(!is_smi(existing_value), IsAccessorInfo(existing_value));
                // DCHECK_IMPLIES(!is_smi(existing_value), Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->length_string() || Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->name_string());
                if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else {
                    // The computed value appears before the existing one. Set the
                    // existing entry's enum index to that of the computed one.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Data,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::Data) ends here
            if is_accessor_pair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let mut updated = false;
                match value_kind {
                    ClassBoilerplateValueKind::AutoAccessor => {
                        let existing_get_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_GETTER));
                        let existing_set_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        } else if existing_get_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Getter,
                                value,
                                RELEASE_STORE,
                            );
                            updated = true;
                        } else if existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Setter,
                                Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(value.base)).wrapping_add(1)),
                                RELEASE_STORE,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplateValueKind::Getter | ClassBoilerplateValueKind::Setter => {
                        let component: AccessorComponent = if matches!(value_kind, ClassBoilerplateValueKind::Getter) {
                            AccessorComponent::ACCESSOR_GETTER
                        } else {
                            AccessorComponent::ACCESSOR_SETTER
                        };
                        let existing_component_index = get_existing_value_index(current_pair.get(component));
                        if existing_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Accessor,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(pair.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_computed,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                }
            }
        }
    }
}

pub unsafe fn add_to_dictionary_template_swiss_name_dictionary(
    isolate: Ptr<Isolate>,
    dictionary: Handle_2<SwissNameDictionary>,
    key: Handle_2<Name>,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) {
    let entry =
        dictionary.find_entry_direct_handle(isolate, DirectHandle::<Object, Handle<Object>>::from_handle_name(key));
    let is_elements_dictionary = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if SwissNameDictionary::IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let mut details = PropertyDetails::with_kind_and_constness(
            if !matches!(value_kind, ClassBoilerplateValueKind::Data) {
                PropertyKind::Accessor
            } else {
                PropertyKind::Data
            },
            DONT_ENUM,
            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
            enum_order,
        );
        let value_handle: DirectHandle<Object, Handle<Object>> =
            if matches!(value_kind, ClassBoilerplateValueKind::Data) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(value, isolate))
            } else {
                // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
                //     ClassBoilerplate::AutoAccessor);
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair)
            };
        // Add value to the dictionary without updating next enumeration index.
        let dict = <DirectHandle<SwissNameDictionary>>::from_handle(dictionary_add_no_update_next_enumeration_index(
            isolate,
            dictionary,
            DirectHandle::from_handle(key),
            value_handle,
            details,
        ));
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        check_eq_5!(dict.deref(), dictionary.deref(), c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if SwissNameDictionary::IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            dictionary.details_at_internal_index(entry).dictionary_index()
        };
        let enum_order_computed: i32 = if SwissNameDictionary::IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value = dictionary.value_at(entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(current_pair.getter());
                let existing_setter_index = get_existing_value_index(current_pair.setter());
                // At least one of the accessors must already be defined.
                // DCHECK(existing_getter_index >= 0 || existing_setter_index >= 0);
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to Data.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put_internal_index(entry, details);
                    dictionary.value_at_put_internal_index(entry, TaggedObject::from_tagged_impl(value.base));
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    current_pair.set_getter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    current_pair.set_setter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    // DCHECK(key_index < existing_getter_index || existing_getter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(key_index < existing_setter_index || existing_setter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(existing_getter_index != ACCESSOR_NOT_DEFINED || existing_setter_index != ACCESSOR_NOT_DEFINED);
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = dictionary.details_at_internal_index(entry);
                        details = details.set_index(enum_order_computed);
                        dictionary.details_at_put_internal_index(entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                // DCHECK(value_kind == ClassBoilerplate::Data);
                // DCHECK_IMPLIES(!is_smi(existing_value), IsAccessorInfo(existing_value));
                // DCHECK_IMPLIES(!is_smi(existing_value), Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->length_string() || Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->name_string());
                if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put_internal_index(entry, details);
                    dictionary.value_at_put_internal_index(entry, TaggedObject::from_tagged_impl(value.base));
                } else {
                    // The computed value appears before the existing one. Set the
                    // existing entry's enum index to that of the computed one.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Data,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put_internal_index(entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::Data) ends here
            if is_accessor_pair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let mut updated = false;
                match value_kind {
                    ClassBoilerplateValueKind::AutoAccessor => {
                        let existing_get_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_GETTER));
                        let existing_set_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        } else if existing_get_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Getter,
                                value,
                                RELEASE_STORE,
                            );
                            updated = true;
                        } else if existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Setter,
                                Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(value.base)).wrapping_add(1)),
                                RELEASE_STORE,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplateValueKind::Getter | ClassBoilerplateValueKind::Setter => {
                        let component: AccessorComponent = if matches!(value_kind, ClassBoilerplateValueKind::Getter) {
                            AccessorComponent::ACCESSOR_GETTER
                        } else {
                            AccessorComponent::ACCESSOR_SETTER
                        };
                        let existing_component_index = get_existing_value_index(current_pair.get(component));
                        if existing_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Accessor,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put_internal_index(entry, details);
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                dictionary.details_at_put_internal_index(entry, details);
                dictionary.value_at_put_internal_index(entry, TaggedObject::from_tagged_impl(pair.deref().base.base));
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_computed,
                    );
                    dictionary.details_at_put_internal_index(entry, details);
                }
            }
        }
    }
}

pub unsafe fn add_to_dictionary_template_name_dictionary_local_isolate(
    isolate: Ptr<LocalIsolate>,
    dictionary: Handle_2<NameDictionary>,
    key: Handle_2<Name>,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) {
    let mut entry = dictionary.find_entry::<LocalIsolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_handle(key));
    let is_elements_dictionary = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let mut details = PropertyDetails::with_kind_and_constness(
            if !matches!(value_kind, ClassBoilerplateValueKind::Data) {
                PropertyKind::Accessor
            } else {
                PropertyKind::Data
            },
            DONT_ENUM,
            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
            enum_order,
        );
        let value_handle: DirectHandle<Object, Handle<Object>> =
            if matches!(value_kind, ClassBoilerplateValueKind::Data) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged_local_isolate(
                    value, isolate,
                ))
            } else {
                // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
                //     ClassBoilerplate::AutoAccessor);
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair)
            };
        // Add value to the dictionary without updating next enumeration index.
        let dict =
            <DirectHandle<NameDictionary>>::from_handle(dictionary_add_no_update_next_enumeration_index_isolate::<
                _,
                { MAX_CAPACITY },
            >(
                isolate,
                dictionary,
                DirectHandle::from_handle(key),
                value_handle,
                details,
                entry.p(),
            ));
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        check_eq_5!(dict.deref(), dictionary.deref(), c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            dictionary.details_at_name_dictionary(entry).dictionary_index()
        };
        let enum_order_computed: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value = dictionary.value_at(entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(current_pair.getter());
                let existing_setter_index = get_existing_value_index(current_pair.setter());
                // At least one of the accessors must already be defined.
                // DCHECK(existing_getter_index >= 0 || existing_setter_index >= 0);
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to Data.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    current_pair.set_getter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    current_pair.set_setter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    // DCHECK(key_index < existing_getter_index || existing_getter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(key_index < existing_setter_index || existing_setter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(existing_getter_index != ACCESSOR_NOT_DEFINED || existing_setter_index != ACCESSOR_NOT_DEFINED);
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = dictionary.details_at_name_dictionary(entry);
                        details = details.set_index(enum_order_computed);
                        dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                // DCHECK(value_kind == ClassBoilerplate::Data);
                // DCHECK_IMPLIES(!is_smi(existing_value), IsAccessorInfo(existing_value));
                // DCHECK_IMPLIES(!is_smi(existing_value), Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->length_string() || Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->name_string());
                if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else {
                    // The computed value appears before the existing one. Set the
                    // existing entry's enum index to that of the computed one.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Data,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::Data) ends here
            if is_accessor_pair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let mut updated = false;
                match value_kind {
                    ClassBoilerplateValueKind::AutoAccessor => {
                        let existing_get_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_GETTER));
                        let existing_set_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        } else if existing_get_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Getter,
                                value,
                                RELEASE_STORE,
                            );
                            updated = true;
                        } else if existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Setter,
                                Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(value.base)).wrapping_add(1)),
                                RELEASE_STORE,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplateValueKind::Getter | ClassBoilerplateValueKind::Setter => {
                        let component: AccessorComponent = if matches!(value_kind, ClassBoilerplateValueKind::Getter) {
                            AccessorComponent::ACCESSOR_GETTER
                        } else {
                            AccessorComponent::ACCESSOR_SETTER
                        };
                        let existing_component_index = get_existing_value_index(current_pair.get(component));
                        if existing_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Accessor,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(pair.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_computed,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                }
            }
        }
    }
}

pub unsafe fn add_to_dictionary_template_number_dictionary_local_isolate(
    isolate: Ptr<LocalIsolate>,
    dictionary: Handle_2<NumberDictionary>,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) {
    let mut entry = dictionary.find_entry::<LocalIsolate, u32, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(isolate, key);
    let is_elements_dictionary = true;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let mut details = PropertyDetails::with_kind_and_constness(
            if !matches!(value_kind, ClassBoilerplateValueKind::Data) {
                PropertyKind::Accessor
            } else {
                PropertyKind::Data
            },
            DONT_ENUM,
            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
            enum_order,
        );
        let value_handle: DirectHandle<Object, Handle<Object>> =
            if matches!(value_kind, ClassBoilerplateValueKind::Data) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged_local_isolate(
                    value, isolate,
                ))
            } else {
                // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
                //     ClassBoilerplate::AutoAccessor);
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair)
            };
        // Add value to the dictionary without updating next enumeration index.
        let dict = dictionary_add_no_update_next_enumeration_index_isolate_number_dictionary::<_, { MAX_CAPACITY }>(
            isolate,
            dictionary,
            key,
            value_handle,
            details,
            entry.p(),
        );
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        check_eq_5!(dict.deref(), dictionary.deref(), c"*dict == *dictionary");
        dictionary_update_max_number_key(DirectHandle::from_handle(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            dictionary.details_at_number_dictionary(entry).dictionary_index()
        };
        let enum_order_computed: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value = dictionary.value_at(entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(current_pair.getter());
                let existing_setter_index = get_existing_value_index(current_pair.setter());
                // At least one of the accessors must already be defined.
                // DCHECK(existing_getter_index >= 0 || existing_setter_index >= 0);
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to Data.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    current_pair.set_getter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    current_pair.set_setter(
                        TaggedObject::from_tagged_impl(isolate.factory().null_value().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    // DCHECK(key_index < existing_getter_index || existing_getter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(key_index < existing_setter_index || existing_setter_index == ACCESSOR_NOT_DEFINED);
                    // DCHECK(existing_getter_index != ACCESSOR_NOT_DEFINED || existing_setter_index != ACCESSOR_NOT_DEFINED);
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = dictionary.details_at_number_dictionary(entry);
                        details = details.set_index(enum_order_computed);
                        dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                // DCHECK(value_kind == ClassBoilerplate::Data);
                // DCHECK_IMPLIES(!is_smi(existing_value), IsAccessorInfo(existing_value));
                // DCHECK_IMPLIES(!is_smi(existing_value), Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->length_string() || Cast<AccessorInfo>(existing_value)->name() ==
                //     *isolate->factory()->name_string());
                if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_existing,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(value.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                } else {
                    // The computed value appears before the existing one. Set the
                    // existing entry's enum index to that of the computed one.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Data,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::Data) ends here
            if is_accessor_pair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let mut updated = false;
                match value_kind {
                    ClassBoilerplateValueKind::AutoAccessor => {
                        let existing_get_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_GETTER));
                        let existing_set_component_index =
                            get_existing_value_index(current_pair.get(AccessorComponent::ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        } else if existing_get_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Getter,
                                value,
                                RELEASE_STORE,
                            );
                            updated = true;
                        } else if existing_set_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(
                                current_pair,
                                ClassBoilerplateValueKind::Setter,
                                Smi::from_int(Smi::to_int(TaggedObject::from_tagged_impl(value.base)).wrapping_add(1)),
                                RELEASE_STORE,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplateValueKind::Getter | ClassBoilerplateValueKind::Setter => {
                        let component: AccessorComponent = if matches!(value_kind, ClassBoilerplateValueKind::Getter) {
                            AccessorComponent::ACCESSOR_GETTER
                        } else {
                            AccessorComponent::ACCESSOR_SETTER
                        };
                        let existing_component_index = get_existing_value_index(current_pair.get(component));
                        if existing_component_index < key_index {
                            set_accessor_placeholder_indices_with_tag(current_pair, value_kind, value, RELEASE_STORE);
                            updated = true;
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::with_kind_and_constness(
                            PropertyKind::Accessor,
                            DONT_ENUM,
                            PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                            enum_order_computed,
                        );
                        dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(pair.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::with_kind_and_constness(
                        PropertyKind::Data,
                        DONT_ENUM,
                        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                        enum_order_computed,
                    );
                    dictionary.details_at_put::<BaseDictionaryShape<u32>, NumberDictionaryShape, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
                }
            }
        }
    }
}

rt::forward!(Ptr<Isolate> as AddToDictionaryTemplate<NameDictionary>: add_to_dictionary_template(isolate: Self, dictionary: Handle_2<NameDictionary>, key: Handle_2<Name>, key_index: i32, value_kind: ClassBoilerplateValueKind, value: TaggedSmi) = add_to_dictionary_template_name_dictionary_isolate);
rt::forward!(Ptr<Isolate> as AddToDictionaryTemplateNumberDictionary: add_to_dictionary_template(isolate: Self, dictionary: Handle_2<NumberDictionary>, key: u32, key_index: i32, value_kind: ClassBoilerplateValueKind, value: TaggedSmi) = add_to_dictionary_template_number_dictionary_isolate);
rt::forward!(Ptr<Isolate> as AddToDictionaryTemplate<SwissNameDictionary>: add_to_dictionary_template(isolate: Self, dictionary: Handle_2<SwissNameDictionary>, key: Handle_2<Name>, key_index: i32, value_kind: ClassBoilerplateValueKind, value: TaggedSmi) = add_to_dictionary_template_swiss_name_dictionary);
rt::forward!(Ptr<LocalIsolate> as AddToDictionaryTemplate<NameDictionary>: add_to_dictionary_template(isolate: Self, dictionary: Handle_2<NameDictionary>, key: Handle_2<Name>, key_index: i32, value_kind: ClassBoilerplateValueKind, value: TaggedSmi) = add_to_dictionary_template_name_dictionary_local_isolate);
rt::forward!(Ptr<LocalIsolate> as AddToDictionaryTemplateNumberDictionary: add_to_dictionary_template(isolate: Self, dictionary: Handle_2<NumberDictionary>, key: u32, key_index: i32, value_kind: ClassBoilerplateValueKind, value: TaggedSmi) = add_to_dictionary_template_number_dictionary_local_isolate);

/// Helper class that eases building of a properties, elements and computed
/// properties templates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDescriptor<IsolateT> {
    pub property_slack: i32,
    pub property_count: i32,
    pub next_enumeration_index: i32,
    pub element_count: i32,
    pub computed_count: i32,
    pub current_computed_index: u32,
    pub descriptor_array_template: Handle_2<DescriptorArray>,
    /// Is either a NameDictionary or SwissNameDictionary.
    pub properties_dictionary_template: Handle_2<HeapObject>,
    pub elements_dictionary_template: Handle_2<NumberDictionary>,
    pub computed_properties: Handle_2<FixedArray>,
    /// This temporary handle is used for storing to descriptor array.
    pub temp_handle: Handle<Object>,
    pub _of: PhantomData<IsolateT>,
}

impl<IsolateT: Copy> ObjectDescriptor<IsolateT> {
    #[inline]
    pub unsafe fn inc_computed_count(&self) { self.m().computed_count = self.computed_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn inc_properties_count(&self) { self.m().property_count = self.property_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn inc_elements_count(&self) { self.m().element_count = self.element_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn new(property_slack: i32) -> Self {
        Self {
            property_slack,
            property_count: 0,
            next_enumeration_index: PropertyDetails::INITIAL_INDEX,
            element_count: 0,
            computed_count: 0,
            current_computed_index: 0,
            descriptor_array_template: Handle_2::new(),
            properties_dictionary_template: Handle_2::new(),
            elements_dictionary_template: Handle_2::new(),
            computed_properties: Handle_2::new(),
            temp_handle: Handle::new(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn has_dictionary_properties(&self) -> bool {
        self.computed_count > 0 || self.property_count.wrapping_add(self.property_slack) > MAX_NUMBER_OF_DESCRIPTORS
    }

    #[inline]
    pub unsafe fn properties_template(&self) -> Handle<Object> {
        if self.has_dictionary_properties() {
            Handle::<Object>::from_handle(self.properties_dictionary_template)
        } else {
            cast::<Object, DescriptorArray, _, Handle<Object>>(self.descriptor_array_template)
        }
    }

    #[inline]
    pub unsafe fn elements_template(&self) -> Handle_2<NumberDictionary> { self.elements_dictionary_template }

    #[inline]
    pub unsafe fn computed_properties(&self) -> Handle_2<FixedArray> { self.computed_properties }

    #[inline]
    pub unsafe fn add_constant<const N: u32>(
        &self,
        isolate: Ptr<IsolateT>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        attribs: PropertyAttributes,
    ) where
        ReadOnlyRoots: New<IsolateT>,
        HashTable<NameDictionary, NameDictionaryShape>: Make<IsolateT, NameDictionary, N>,
        BaseNameDictionaryShape: AsHandle<IsolateT, DirectHandle<Name>>,
    {
        let is_accessor = is_accessor_info(value.deref_object());
        // DCHECK(!IsAccessorPair(*value));
        if self.has_dictionary_properties() {
            let kind: PropertyKind = if is_accessor { PropertyKind::Accessor } else { PropertyKind::Data };
            let enum_order = self.next_enumeration_index;
            self.m().next_enumeration_index = enum_order.wrapping_add(1);
            let details = PropertyDetails::with_kind(kind, attribs, PropertyCellType::NO_CELL, enum_order);
            self.m().properties_dictionary_template =
                Handle_2::<HeapObject>::from_handle(dictionary_add_no_update_next_enumeration_index_isolate::<_, N>(
                    isolate,
                    self.properties_dictionary_template(),
                    name,
                    value,
                    details,
                    Ptr::null(),
                ));
        } else {
            let mut d: Descriptor = if is_accessor {
                Descriptor::accessor_constant(name, value, attribs)
            } else {
                Descriptor::data_constant(name, value, attribs)
            };
            self.descriptor_array_template.append(d.p());
        }
    }

    #[inline]
    pub unsafe fn add_named_property(
        &self,
        isolate: Ptr<IsolateT>,
        name: Handle_2<Name>,
        value_kind: ClassBoilerplateValueKind,
        value_index: i32,
    ) where
        Ptr<IsolateT>: AddToDictionaryTemplate<NameDictionary> + AddToDescriptorArrayTemplate,
    {
        let value = Smi::from_int(value_index);
        if self.has_dictionary_properties() {
            self.update_next_enumeration_index(value_index);
            <Ptr<IsolateT> as AddToDictionaryTemplate<NameDictionary>>::add_to_dictionary_template(
                isolate,
                self.properties_dictionary_template(),
                name,
                value_index,
                value_kind,
                value,
            );
        } else {
            self.temp_handle.patch_value(TaggedObject::from_tagged_impl(value.base));
            <Ptr<IsolateT> as AddToDescriptorArrayTemplate>::add_to_descriptor_array_template(
                isolate,
                <DirectHandle<DescriptorArray>>::from_handle(self.descriptor_array_template),
                <DirectHandle<Name>>::from_handle(name),
                value_kind,
                DirectHandle::<Object, Handle<Object>>::from_handle(self.temp_handle),
            );
        }
    }

    #[inline]
    pub unsafe fn add_indexed_property(
        &self,
        isolate: Ptr<IsolateT>,
        element: u32,
        value_kind: ClassBoilerplateValueKind,
        value_index: i32,
    ) where
        Ptr<IsolateT>: AddToDictionaryTemplateNumberDictionary,
    {
        let value = Smi::from_int(value_index);
        <Ptr<IsolateT> as AddToDictionaryTemplateNumberDictionary>::add_to_dictionary_template(
            isolate,
            self.elements_dictionary_template,
            element,
            value_index,
            value_kind,
            value,
        );
    }

    #[inline]
    pub unsafe fn add_computed(&self, value_kind: ClassBoilerplateValueKind, key_index: i32) {
        let value_index = key_index.wrapping_add(1);
        self.update_next_enumeration_index(value_index);
        let flags = encode_computed_entry(value_kind, key_index as u32);
        self.computed_properties.set(
            {
                let v = self.current_computed_index;
                self.m().current_computed_index = v.wrapping_add(1);
                v
            },
            Smi::from_int(flags),
        );
    }

    #[inline]
    pub unsafe fn update_next_enumeration_index(&self, value_index: i32) {
        let current_index = compute_enumeration_index(value_index);
        // DCHECK_LE(next_enumeration_index, current_index);
        self.m().next_enumeration_index = current_index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn finalize(&self, isolate: Ptr<IsolateT>) {
        if self.has_dictionary_properties() {
            // DCHECK_EQ(current_computed_index, computed_properties->ulength().value());
            if !false {
                self.properties_dictionary_template().set_next_enumeration_index(self.next_enumeration_index);
            }
            // DCHECK(descriptor_array_template->IsSortedNoDuplicates());
        }
    }

    #[inline]
    pub unsafe fn properties_dictionary_template(&self) -> Handle_2<NameDictionary> {
        cast::<NameDictionary, HeapObject, _, _>(self.properties_dictionary_template)
    }
}

impl ObjectDescriptor<Isolate> {
    #[inline]
    pub unsafe fn create_templates(&self, isolate: Ptr<Isolate>) {
        let factory = isolate.factory();
        self.m().descriptor_array_template = factory.empty_descriptor_array();
        self.m().properties_dictionary_template =
            Handle_2::<HeapObject>::from_handle(factory.empty_property_dictionary());
        if self.property_count != 0 || self.computed_count != 0 || self.property_slack != 0 {
            if self.has_dictionary_properties() {
                let need_space_for =
                    self.property_count.wrapping_add(self.computed_count).wrapping_add(self.property_slack);
                self.m().properties_dictionary_template =
                    Handle_2::<HeapObject>::from_handle(NameDictionary::make::<_, 0>(
                        isolate,
                        need_space_for,
                        AllocationType::Old,
                        MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                    ));
            } else {
                self.m().descriptor_array_template = DescriptorArray::allocate_isolate(
                    isolate,
                    0,
                    self.property_count.wrapping_add(self.property_slack),
                    AllocationType::Old,
                );
            }
        }
        self.m().elements_dictionary_template = if self.element_count != 0 || self.computed_count != 0 {
            HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                isolate,
                self.element_count.wrapping_add(self.computed_count) as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            factory.empty_slow_element_dictionary()
        };
        self.m().computed_properties = if self.computed_count != 0 {
            factory.new_fixed_array(self.computed_count as u32, AllocationType::Old, AllocationHint::new())
        } else {
            factory.empty_fixed_array()
        };
        self.m().temp_handle = Handle::<Object>::from_handle_smi(handle(Smi::zero(), isolate));
    }
}

impl ObjectDescriptor<LocalIsolate> {
    #[inline]
    pub unsafe fn create_templates(&self, isolate: Ptr<LocalIsolate>) {
        let factory = isolate.factory();
        self.m().descriptor_array_template = factory.empty_descriptor_array();
        self.m().properties_dictionary_template =
            Handle_2::<HeapObject>::from_handle(factory.empty_property_dictionary());
        if self.property_count != 0 || self.computed_count != 0 || self.property_slack != 0 {
            if self.has_dictionary_properties() {
                let need_space_for =
                    self.property_count.wrapping_add(self.computed_count).wrapping_add(self.property_slack);
                self.m().properties_dictionary_template =
                    Handle_2::<HeapObject>::from_handle(NameDictionary::make::<_, { MAX_CAPACITY }>(
                        isolate,
                        need_space_for,
                        AllocationType::Old,
                        MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                    ));
            } else {
                self.m().descriptor_array_template = DescriptorArray::allocate_local_isolate(
                    isolate,
                    0,
                    self.property_count.wrapping_add(self.property_slack),
                    AllocationType::Old,
                );
            }
        }
        self.m().elements_dictionary_template = if self.element_count != 0 || self.computed_count != 0 {
            HashTable::<NumberDictionary, NumberDictionaryShape>::make_local_isolate::<{ MAX_CAPACITY }>(
                isolate,
                self.element_count.wrapping_add(self.computed_count) as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            factory.empty_slow_element_dictionary()
        };
        self.m().computed_properties = if self.computed_count != 0 {
            factory.new_fixed_array(self.computed_count as u32, AllocationType::Old, AllocationHint::new())
        } else {
            factory.empty_fixed_array()
        };
        self.m().temp_handle = Handle::<Object>::from_handle_smi(handle_local_isolate(Smi::zero(), isolate));
    }
}

pub trait AddToDescriptorArrayTemplate: Sized {
    unsafe fn add_to_descriptor_array_template(
        isolate: Self,
        descriptor_array_template: DirectHandle<DescriptorArray>,
        name: DirectHandle<Name>,
        value_kind: ClassBoilerplateValueKind,
        value: DirectHandle<Object, Handle<Object>>,
    );
}

pub trait AddToDictionaryTemplate<Dictionary>: Sized {
    unsafe fn add_to_dictionary_template(
        isolate: Self,
        dictionary: Handle_2<Dictionary>,
        key: Handle_2<Name>,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    );
}

pub trait AddToDictionaryTemplateNumberDictionary: Sized {
    unsafe fn add_to_dictionary_template(
        isolate: Self,
        dictionary: Handle_2<NumberDictionary>,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    );
}

impl ClassBoilerplate {
    pub unsafe fn add_to_properties_template<IsolateT: Copy, PropertyDict: Copy>(
        isolate: Ptr<IsolateT>,
        dictionary: Handle_2<PropertyDict>,
        name: Handle_2<Name>,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    ) where
        Ptr<IsolateT>: AddToDictionaryTemplate<PropertyDict>,
    {
        <Ptr<IsolateT> as AddToDictionaryTemplate<PropertyDict>>::add_to_dictionary_template(
            isolate, dictionary, name, key_index, value_kind, value,
        );
    }

    pub unsafe fn add_to_elements_template<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        dictionary: Handle_2<NumberDictionary>,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    ) where
        Ptr<IsolateT>: AddToDictionaryTemplateNumberDictionary,
    {
        <Ptr<IsolateT> as AddToDictionaryTemplateNumberDictionary>::add_to_dictionary_template(
            isolate, dictionary, key, key_index, value_kind, value,
        );
    }

    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        expr: Ptr<ClassLiteral>,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let factory = isolate.factory();
        let mut static_desc = ObjectDescriptor::<Isolate>::new(Self::MINIMUM_CLASS_PROPERTIES_COUNT);
        let mut instance_desc = ObjectDescriptor::<Isolate>::new(Self::MINIMUM_PROTOTYPE_PROPERTIES_COUNT);
        let mut i: i32 = 0;
        while i < expr.public_members().length() {
            let property = *expr.public_members().at(i);
            let desc: Ptr<ObjectDescriptor<Isolate>> =
                if property.is_static() { static_desc.p() } else { instance_desc.p() };
            if property.is_computed_name() {
                if !matches!(property.kind(), ClassLiteralPropertyKind::FIELD) {
                    desc.inc_computed_count();
                }
            } else if property.key().as_literal_mut().is_property_name() {
                desc.inc_properties_count();
            } else {
                desc.inc_elements_count();
            }
            i += 1;
        }
        //
        // Initialize class object template.
        //
        static_desc.create_templates(isolate);
        // Add length_accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        static_desc.add_constant::<0>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.function_length_accessor()),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        static_desc.add_constant::<0>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.name_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.function_name_accessor()),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        static_desc.add_constant::<0>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.prototype_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.function_prototype_accessor()),
            attribs,
        );
        let class_positions = <DirectHandle<ClassPositions>>::from_handle(
            factory.new_class_positions::<Isolate>(expr.start_position(), expr.end_position()),
        );
        static_desc.add_constant::<0>(
            isolate,
            DirectHandle::from_handle_symbol(factory.class_positions_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_class_positions(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        instance_desc.create_templates(isolate);
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(Self::CONSTRUCTOR_ARGUMENT_INDEX as i32).base),
            isolate,
        );
        instance_desc.add_constant::<0>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::FIRST_DYNAMIC_ARGUMENT_INDEX as i32;
        let mut i: i32 = 0;
        while i < expr.public_members().length() {
            'next: {
                let property = *expr.public_members().at(i);
                let mut value_kind = ClassBoilerplateValueKind::Data;
                let value_index = dynamic_argument_index;
                match property.kind() {
                    ClassLiteralPropertyKind::METHOD => {
                        value_kind = ClassBoilerplateValueKind::Data;
                    }
                    ClassLiteralPropertyKind::GETTER => {
                        value_kind = ClassBoilerplateValueKind::Getter;
                    }
                    ClassLiteralPropertyKind::SETTER => {
                        value_kind = ClassBoilerplateValueKind::Setter;
                    }
                    ClassLiteralPropertyKind::FIELD => {
                        // DCHECK_IMPLIES(property->is_computed_name(), !property->is_private());
                        if property.is_computed_name() {
                            dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                        }
                        break 'next;
                    }
                    ClassLiteralPropertyKind::AUTO_ACCESSOR => {
                        value_kind = ClassBoilerplateValueKind::AutoAccessor;
                        // Auto-accessors have two arguments (getter and setter).
                        dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                    }
                }
                let desc: Ptr<ObjectDescriptor<Isolate>> =
                    if property.is_static() { static_desc.p() } else { instance_desc.p() };
                if property.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2); // Computed name and value indices.
                    desc.add_computed(value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = property.key().as_literal_mut();
                let mut index: u32 = 0;
                if key_literal.as_array_index(index.p()) {
                    desc.add_indexed_property(isolate, index, value_kind, value_index);
                } else {
                    let name = Handle_2::<String>::from_handle(key_literal.as_raw_property_name().string());
                    // DCHECK(is_internalized_string(*name));
                    desc.add_named_property(isolate, Handle_2::from_handle(name), value_kind, value_index);
                }
            }
            i += 1;
        }
        static_desc.finalize(isolate);
        instance_desc.finalize(isolate);
        let result = indirect_handle_with_isolate(
            FactoryBase::<Factory>::make_with_allocation::<Isolate>(
                &*factory,
                allocation,
                dynamic_argument_index.p(),
                Ptr::to(&mut static_desc.properties_template()),
                Ptr::to(&mut static_desc.elements_template()),
                Ptr::to(&mut static_desc.computed_properties()),
                Ptr::to(&mut instance_desc.properties_template()),
                Ptr::to(&mut instance_desc.elements_template()),
                Ptr::to(&mut instance_desc.computed_properties()),
            ),
            isolate,
        );
        scope.close_and_escape(result)
    }

    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        expr: Ptr<ClassLiteral>,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        rt::object!(scope = LocalHandleScope::construct(isolate));
        let factory = isolate.factory();
        let mut static_desc = ObjectDescriptor::<LocalIsolate>::new(Self::MINIMUM_CLASS_PROPERTIES_COUNT);
        let mut instance_desc = ObjectDescriptor::<LocalIsolate>::new(Self::MINIMUM_PROTOTYPE_PROPERTIES_COUNT);
        let mut i: i32 = 0;
        while i < expr.public_members().length() {
            let property = *expr.public_members().at(i);
            let desc: Ptr<ObjectDescriptor<LocalIsolate>> =
                if property.is_static() { static_desc.p() } else { instance_desc.p() };
            if property.is_computed_name() {
                if !matches!(property.kind(), ClassLiteralPropertyKind::FIELD) {
                    desc.inc_computed_count();
                }
            } else if property.key().as_literal_mut().is_property_name() {
                desc.inc_properties_count();
            } else {
                desc.inc_elements_count();
            }
            i += 1;
        }
        //
        // Initialize class object template.
        //
        static_desc.create_templates(isolate);
        // Add length_accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        static_desc.add_constant::<{ MAX_CAPACITY }>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(
                factory.function_length_accessor(),
            ),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        static_desc.add_constant::<{ MAX_CAPACITY }>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.name_string()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(factory.function_name_accessor()),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        static_desc.add_constant::<{ MAX_CAPACITY }>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.prototype_string()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(
                factory.function_prototype_accessor(),
            ),
            attribs,
        );
        let class_positions = <DirectHandle<ClassPositions>>::from_handle(
            factory.new_class_positions::<LocalIsolate>(expr.start_position(), expr.end_position()),
        );
        static_desc.add_constant::<{ MAX_CAPACITY }>(
            isolate,
            DirectHandle::from_handle_symbol(factory.class_positions_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_class_positions(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        instance_desc.create_templates(isolate);
        let value = DirectHandle::<Object, Handle<Object>>::with_object_local_isolate(
            TaggedObject::from_tagged_impl(Smi::from_int(Self::CONSTRUCTOR_ARGUMENT_INDEX as i32).base),
            isolate,
        );
        instance_desc.add_constant::<{ MAX_CAPACITY }>(
            isolate,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::FIRST_DYNAMIC_ARGUMENT_INDEX as i32;
        let mut i: i32 = 0;
        while i < expr.public_members().length() {
            'next: {
                let property = *expr.public_members().at(i);
                let mut value_kind = ClassBoilerplateValueKind::Data;
                let value_index = dynamic_argument_index;
                match property.kind() {
                    ClassLiteralPropertyKind::METHOD => {
                        value_kind = ClassBoilerplateValueKind::Data;
                    }
                    ClassLiteralPropertyKind::GETTER => {
                        value_kind = ClassBoilerplateValueKind::Getter;
                    }
                    ClassLiteralPropertyKind::SETTER => {
                        value_kind = ClassBoilerplateValueKind::Setter;
                    }
                    ClassLiteralPropertyKind::FIELD => {
                        // DCHECK_IMPLIES(property->is_computed_name(), !property->is_private());
                        if property.is_computed_name() {
                            dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                        }
                        break 'next;
                    }
                    ClassLiteralPropertyKind::AUTO_ACCESSOR => {
                        value_kind = ClassBoilerplateValueKind::AutoAccessor;
                        // Auto-accessors have two arguments (getter and setter).
                        dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                    }
                }
                let desc: Ptr<ObjectDescriptor<LocalIsolate>> =
                    if property.is_static() { static_desc.p() } else { instance_desc.p() };
                if property.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2); // Computed name and value indices.
                    desc.add_computed(value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = property.key().as_literal_mut();
                let mut index: u32 = 0;
                if key_literal.as_array_index(index.p()) {
                    desc.add_indexed_property(isolate, index, value_kind, value_index);
                } else {
                    let name = Handle_2::<String>::from_handle(key_literal.as_raw_property_name().string());
                    // DCHECK(is_internalized_string(*name));
                    desc.add_named_property(isolate, Handle_2::from_handle(name), value_kind, value_index);
                }
            }
            i += 1;
        }
        static_desc.finalize(isolate);
        instance_desc.finalize(isolate);
        let result = indirect_handle_with_isolate_local_isolate(
            factory.make_with_allocation::<LocalIsolate>(
                allocation,
                dynamic_argument_index.p(),
                Ptr::to(&mut static_desc.properties_template()),
                Ptr::to(&mut static_desc.elements_template()),
                Ptr::to(&mut static_desc.computed_properties()),
                Ptr::to(&mut instance_desc.properties_template()),
                Ptr::to(&mut instance_desc.elements_template()),
                Ptr::to(&mut instance_desc.computed_properties()),
            ),
            isolate,
        );
        scope.close_and_escape_class_boilerplate(result)
    }
}

impl ArrayBoilerplateDescription {
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {
        print_brief(
            print_str(print_str(print_str(os, c" ".p()), elements_kind_to_string(self.elements_kind())), c", ".p()),
            Ptr::to(&mut Brief::new(self.constant_elements().base.base)),
        );
    }
}

impl RegExpBoilerplateDescription {
    /// Dispatched behavior.
    pub unsafe fn brief_print_details(&self, os: Ptr<ostream>) {
        // Note: keep boilerplate layout synced with JSRegExp layout.
        const { assert!(offset_of!(JSRegExp, data) == JSObject::HEADER_SIZE as usize) };
        const { assert!(offset_of!(JSRegExp, flags) == offset_of!(JSRegExp, data) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::HEADER_SIZE as usize == offset_of!(JSRegExp, flags) + TAGGED_SIZE as usize) };
        let isolate = get_current_isolate_for_sandbox();
        print_str(
            print_brief(print_str(os, c" ".p()), Ptr::to(&mut Brief::new(self.data(isolate).base.base))),
            c", ".p(),
        )
        .shl_i32(self.flags());
    }
}
