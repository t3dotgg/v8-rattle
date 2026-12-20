// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/literal-objects-inl.h, src/objects/literal-objects.cc, src/objects/literal-objects.h

use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::{ast, modules};
use crate::src::ast::ast::{AstNode, ClassLiteral, ClassLiteralProperty, ClassLiteralPropertyKind, Literal, NullValue};
use crate::src::ast::ast_value_factory::{AstRawString, Factory};
use crate::src::ast::modules::NewFixedArray;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::logging::{check_le, cmp_eq_impl_tagged, unreachable, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, MinimumCapacity, RELEASE_STORE, ReleaseStoreTag, TAGGED_SIZE,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_tagged, indirect_handle_with_isolate,
    indirect_handle_with_isolate_local_isolate,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::{factory, factory_base};
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, ConstructWithCallable, ConstructWithId, ConstructWithSource, EmptyFixedArray,
    FactoryBase, MakeWithIsolateAndBoilerplate, RootsTable,
};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, HAS_DETAILS,
    IS_ORDERED_DICTIONARY_TYPE, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryBaseShape,
    NumberDictionaryShape,
};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_string};
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, Objects, Objects_2, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_accessor_info, is_accessor_pair};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{AccessorComponent, Brief, Object, WriteBarrierMode, print_brief};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, MAX_NUMBER_OF_DESCRIPTORS, PropertyAttributes, PropertyCellType, PropertyDetails,
    PropertyKind, READ_ONLY,
};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::{AccessorPair, Struct};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionInternalizedString};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union3;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::{IsolateForSandbox, get_current_isolate_for_sandbox};
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::REGEXP_DATA_TRUSTED_POINTER_TAG;
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_generator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeSharedClosureInfo {
    pub base: Struct,
    pub boilerplate_description: TaggedMember<ObjectBoilerplateDescription>,
    pub closure_feedback_cell_array: TaggedMember<ClosureFeedbackCellArray>,
    pub context: TaggedMember<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescription {
    pub base: TaggedArrayBase<ObjectBoilerplateDescription, Object>,
    /// length / optional_padding live in FixedArrayBase.
    pub backing_store_size: TaggedMember<Smi>,
    pub flags: TaggedMember<Smi>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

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
    pub unsafe fn objects(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects_mut(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

rt::forward!(ObjectBoilerplateDescription as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);
rt::forward!(ObjectBoilerplateDescription as Objects<Object, MainCage>: objects(this: *const Self) -> *const [TaggedMember<Object>; 0] = Self::objects);
rt::forward!(ObjectBoilerplateDescription as Objects_2<Object>: objects(this: *mut Self) -> *mut [TaggedMember<Object>; 0] = Self::objects_mut);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBoilerplateDescription {
    pub base: Struct,
    pub flags: TaggedMember<Smi>,
    pub constant_elements: TaggedMember<FixedArrayBase>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBoilerplateDescription {
    pub base: Struct,
    pub data: TrustedPointerMember<RegExpData>,
    pub flags: TaggedMember<Smi>,
}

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
    pub unsafe fn make_isolate(
        isolate: *mut Isolate,
        boilerplate: u32,
        backing_store_size: u32,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let capacity = boilerplate.wrapping_mul(Self::ELEMENTS_PER_ENTRY as u32);
        check_le!(capacity, c"capacity <= kMaxCapacity");
        // Note we explicitly do NOT canonicalize to the
        // empty_object_boilerplate_description here since `flags` may be modified
        // even on empty descriptions.

        let mut no_gc = optional::<DisallowGarbageCollection>::new();
        let result =
            cast::<Self, Self, _, Handle<Self>>(<TaggedArrayBase<Self, Object>>::allocate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, capacity, &raw mut no_gc, allocation, AllocationHint::new()
            ));
        Self::set_flags(result.arrow().arrow(), 0);
        Self::set_backing_store_size(result.arrow().arrow(), backing_store_size as i32);
        memset_tagged_slot_base(
            TaggedArrayBase::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.deref().arrow() as *const TaggedArrayBase<Self, Object>
            )
            .base,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        boilerplate: u32,
        backing_store_size: u32,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let capacity = boilerplate.wrapping_mul(Self::ELEMENTS_PER_ENTRY as u32);
        check_le!(capacity, c"capacity <= kMaxCapacity");
        // Note we explicitly do NOT canonicalize to the
        // empty_object_boilerplate_description here since `flags` may be modified
        // even on empty descriptions.

        let mut no_gc = optional::<DisallowGarbageCollection>::new();
        let result =
            cast::<Self, Self, _, Handle<Self>>(<TaggedArrayBase<Self, Object>>::allocate_local_isolate::<
                { Self::MAP_ROOT_INDEX as u16 },
            >(
                isolate, capacity, &raw mut no_gc, allocation, AllocationHint::new()
            ));
        Self::set_flags(result.arrow().arrow(), 0);
        Self::set_backing_store_size(result.arrow().arrow(), backing_store_size as i32);
        memset_tagged_slot_base(
            TaggedArrayBase::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.deref().arrow() as *const TaggedArrayBase<Self, Object>
            )
            .base,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_local_isolate(isolate).undefined_value()),
            capacity as usize,
        );
        result
    }
}

rt::forward!(ObjectBoilerplateDescription as MakeWithIsolateAndBoilerplate<Isolate>: make(isolate: *mut Isolate, boilerplate: u32, backing_store_size: u32, allocation: AllocationType) -> Handle<ObjectBoilerplateDescription> = Self::make_isolate);
rt::forward!(ObjectBoilerplateDescription as MakeWithIsolateAndBoilerplate<LocalIsolate>: make(isolate: *mut LocalIsolate, boilerplate: u32, backing_store_size: u32, allocation: AllocationType) -> Handle<ObjectBoilerplateDescription> = Self::make_local_isolate);

impl ObjectBoilerplateDescription {
    /// Number of boilerplate properties and properties with computed names.
    #[inline]
    pub unsafe fn backing_store_size(this: *const Self) -> i32 { (*this).backing_store_size.load_smi().value() }

    #[inline]
    pub unsafe fn set_backing_store_size(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).backing_store_size,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// ObjectLiteral::Flags for nested object literals.
    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags.load_smi().value() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).flags,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn name(this: *const Self, index: i32) -> TaggedUnionInternalizedString {
        cast::<Union3<Smi, InternalizedString, HeapNumber>, Object, _, _>(<TaggedArrayBase<Self, Object>>::get(
            this as *const TaggedArrayBase<Self, Object>,
            Self::name_index(index) as u32,
        ))
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: i32) -> TaggedObject {
        <TaggedArrayBase<Self, Object>>::get(
            this as *const TaggedArrayBase<Self, Object>,
            Self::value_index(index) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_key_value(this: *mut Self, index: i32, key: TaggedUnionInternalizedString, value: TaggedObject) {
        rt::dcheck!((index as u32 as i128) < Self::boilerplate_properties_count(this) as i128);
        <TaggedArrayBase<Self, Object>>::set_value(
            this as *mut TaggedArrayBase<Self, Object>,
            Self::name_index(index) as u32,
            key.base,
            DEFAULT_MODE,
        );
        <TaggedArrayBase<Self, Object>>::set_value(
            this as *mut TaggedArrayBase<Self, Object>,
            Self::value_index(index) as u32,
            value,
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, index: i32, value: TaggedObject) {
        rt::dcheck!((index as u32 as i128) < Self::boilerplate_properties_count(this) as i128);
        <TaggedArrayBase<Self, Object>>::set_value(
            this as *mut TaggedArrayBase<Self, Object>,
            Self::value_index(index) as u32,
            value,
            DEFAULT_MODE,
        );
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn boilerplate_properties_count(this: *const Self) -> i32 {
        let cap = *SafeHeapObjectSize::value_move(&mut TaggedArrayBase::capacity(
            this as *const TaggedArrayBase<Self, Object>,
        ));
        rt::dcheck!(0 == cap % Self::ELEMENTS_PER_ENTRY as u32);
        (cap / Self::ELEMENTS_PER_ENTRY as u32) as i32
    }
}

impl ClassBoilerplate {
    //
    // ClassBoilerplate

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        arguments_count: i32,
        static_properties_template: TaggedObject,
        static_elements_template: TaggedObject,
        static_computed_properties: Tagged<FixedArray>,
        instance_properties_template: TaggedObject,
        instance_elements_template: TaggedObject,
        instance_computed_properties: Tagged<FixedArray>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).class_boilerplate_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).arguments_count, Smi::from_int(arguments_count));
        TaggedMember::construct_with_witness(
            &raw mut (*this).static_properties_template,
            witness,
            static_properties_template,
        );
        TaggedMember::construct_with_witness(
            &raw mut (*this).static_elements_template,
            witness,
            static_elements_template,
        );
        TaggedMember::construct_with_witness(
            &raw mut (*this).static_computed_properties,
            witness,
            static_computed_properties,
        );
        TaggedMember::construct_with_witness(
            &raw mut (*this).instance_properties_template,
            witness,
            instance_properties_template,
        );
        TaggedMember::construct_with_witness(
            &raw mut (*this).instance_elements_template,
            witness,
            instance_elements_template,
        );
        TaggedMember::construct_with_witness(
            &raw mut (*this).instance_computed_properties,
            witness,
            instance_computed_properties,
        );
    }

    #[inline]
    pub unsafe fn static_properties_template(this: *const Self) -> TaggedObject {
        (*this).static_properties_template.load_object()
    }

    #[inline]
    pub unsafe fn static_elements_template(this: *const Self) -> TaggedObject {
        (*this).static_elements_template.load_object()
    }

    #[inline]
    pub unsafe fn static_computed_properties(this: *const Self) -> Tagged<FixedArray> {
        (*this).static_computed_properties.load()
    }

    #[inline]
    pub unsafe fn instance_properties_template(this: *const Self) -> TaggedObject {
        (*this).instance_properties_template.load_object()
    }

    #[inline]
    pub unsafe fn instance_elements_template(this: *const Self) -> TaggedObject {
        (*this).instance_elements_template.load_object()
    }

    #[inline]
    pub unsafe fn instance_computed_properties(this: *const Self) -> Tagged<FixedArray> {
        (*this).instance_computed_properties.load()
    }
}

impl ArrayBoilerplateDescription {
    //
    // ArrayBoilerplateDescription

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        elements_kind: ElementsKind,
        constant_values: Tagged<FixedArrayBase>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).array_boilerplate_description_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).flags, Smi::from_int(elements_kind as i32));
        TaggedMember::construct_with_witness(&raw mut (*this).constant_elements, witness, constant_values);
    }
}

rt::forward!(ArrayBoilerplateDescription as ConstructWithId<ElementsKind, FixedArrayBase>: construct(this: *mut Self, witness: *const AllocationWitness, elements_kind: ElementsKind, constant_values: Tagged<FixedArrayBase>) = Self::construct);

impl ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> TaggedSmi { (*this).flags.load_smi() }

    #[inline]
    pub unsafe fn constant_elements(this: *const Self) -> Tagged<FixedArrayBase> { (*this).constant_elements.load() }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind {
        ElementsKind::from_raw(Self::flags(this).value() as u8)
    }
}

impl RegExpBoilerplateDescription {
    //
    // RegExpBoilerplateDescription

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        data: Tagged<RegExpData>,
        flags: TaggedSmi,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).regexp_boilerplate_description_map());
        TrustedPointerMember::construct(&raw mut (*this).data, witness, data);
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).flags, flags);
    }
}

rt::forward!(RegExpBoilerplateDescription as ConstructWithSource<Tagged<RegExpData>, TaggedSmi>: construct(this: *mut Self, witness: *const AllocationWitness, data: Tagged<RegExpData>, flags: TaggedSmi) = Self::construct);

impl RegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<RegExpData> {
        TrustedPointerMember::load::<{ REGEXP_DATA_TRUSTED_POINTER_TAG }>(&raw const (*this).data, isolate)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags.load_smi().value() }
}

impl PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        boilerplate_description: Tagged<ObjectBoilerplateDescription>,
        closure_feedback_cell_array: Tagged<ClosureFeedbackCellArray>,
        context: Tagged<Context>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).prototype_shared_closure_info_map());
        TaggedMember::construct_with_witness(
            &raw mut (*this).boilerplate_description,
            witness,
            boilerplate_description,
        );
        TaggedMember::construct_with_witness(
            &raw mut (*this).closure_feedback_cell_array,
            witness,
            closure_feedback_cell_array,
        );
        TaggedMember::construct_with_witness(&raw mut (*this).context, witness, context);
    }
}

rt::forward!(PrototypeSharedClosureInfo as ConstructWithCallable<ObjectBoilerplateDescription, Tagged<ClosureFeedbackCellArray>, Tagged<Context>>: construct(this: *mut Self, witness: *const AllocationWitness, boilerplate_description: Tagged<ObjectBoilerplateDescription>, closure_feedback_cell_array: Tagged<ClosureFeedbackCellArray>, context: Tagged<Context>) = Self::construct);

impl PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn boilerplate_description(this: *const Self) -> Tagged<ObjectBoilerplateDescription> {
        (*this).boilerplate_description.load()
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> Tagged<ClosureFeedbackCellArray> {
        (*this).closure_feedback_cell_array.load()
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged<Context> { (*this).context.load() }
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
            AccessorPair::set_getter(
                pair.arrow(),
                TaggedObject::from_tagged_impl(index.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplateValueKind::Setter => {
            AccessorPair::set_setter(
                pair.arrow(),
                TaggedObject::from_tagged_impl(index.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplateValueKind::AutoAccessor => {
            // Auto-accessor set the pair of consecutive indices in a single call.
            AccessorPair::set_getter(
                pair.arrow(),
                TaggedObject::from_tagged_impl(index.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            AccessorPair::set_setter(
                pair.arrow(),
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
            AccessorPair::set_getter_release_store_tag(
                pair.arrow(),
                TaggedObject::from_tagged_impl(index.base),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplateValueKind::Setter => {
            AccessorPair::set_setter_release_store_tag(
                pair.arrow(),
                TaggedObject::from_tagged_impl(index.base),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplateValueKind::AutoAccessor => {
            // Auto-accessor set the pair of consecutive indices in a single call.
            AccessorPair::set_getter_release_store_tag(
                pair.arrow(),
                TaggedObject::from_tagged_impl(index.base),
                tag,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            AccessorPair::set_setter_release_store_tag(
                pair.arrow(),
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

pub trait NewAccessorPair: Sized {
    unsafe fn new_accessor_pair(this: *mut Self) -> Handle<AccessorPair>;
}

pub unsafe fn add_to_descriptor_array_template<IsolateT: Copy, T: Copy>(
    isolate: *mut IsolateT,
    descriptor_array_template: DirectHandle<DescriptorArray>,
    name: DirectHandle<Name>,
    value_kind: ClassBoilerplateValueKind,
    value: DirectHandle<Object>,
) where
    FactoryBase<T>: NewAccessorPair,
    IsolateT: Factory<T>,
{
    let entry = DescriptorArray::search(
        descriptor_array_template.arrow().arrow().arrow(),
        name.deref(),
        DescriptorArray::number_of_descriptors(descriptor_array_template.arrow().arrow().arrow()) as i32,
        false,
    );
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        rt::local!(d = Descriptor::construct());
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            *d = Descriptor::data_constant(name, value, DONT_ENUM);
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let pair = DirectHandle::from_handle(<FactoryBase<T> as NewAccessorPair>::new_accessor_pair(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            ));
            set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Object, _, _>(value.deref_object()));
            *d = Descriptor::accessor_constant(
                name,
                DirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
                DONT_ENUM,
            );
        }
        DescriptorArray::append(descriptor_array_template.arrow().arrow().arrow(), d);
    } else {
        // Entry found, update it.

        let sorted_index =
            DescriptorArray::get_details(descriptor_array_template.arrow().arrow().arrow(), entry).pointer();
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            let mut d = Descriptor::data_constant(name, value, DONT_ENUM);
            Descriptor::set_sorted_key_index(&raw mut d, sorted_index);
            DescriptorArray::set(descriptor_array_template.arrow().arrow().arrow(), entry, &raw mut d);
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let raw_accessor =
                DescriptorArray::get_strong_value(descriptor_array_template.arrow().arrow().arrow(), entry);
            let pair: Tagged<AccessorPair> = if is_accessor_pair(raw_accessor) {
                cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(raw_accessor)
            } else {
                let new_pair = DirectHandle::from_handle(<FactoryBase<T> as NewAccessorPair>::new_accessor_pair(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ));
                let mut d = Descriptor::accessor_constant(
                    name,
                    DirectHandle::<Object>::from_direct_handle_accessor_pair(new_pair),
                    DONT_ENUM,
                );
                Descriptor::set_sorted_key_index(&raw mut d, sorted_index);
                DescriptorArray::set(descriptor_array_template.arrow().arrow().arrow(), entry, &raw mut d);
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

pub unsafe fn dictionary_add_no_update_next_enumeration_index_isolate<IsolateT: Copy>(
    isolate: *mut IsolateT,
    dictionary: Handle<NameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle<NameDictionary>
where
    Dictionary<NameDictionary, NameDictionaryShape>: Add<
            IsolateT,
            Handle<NameDictionary>,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >,
{
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_no_update_next_enumeration_index::<
        IsolateT,
        Handle<NameDictionary>,
    >(isolate, dictionary, name, value, details, entry_out)
}

pub unsafe fn dictionary_add_no_update_next_enumeration_index(
    isolate: *mut Isolate,
    dictionary: Handle<SwissNameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    details: PropertyDetails,
) -> Handle<SwissNameDictionary> {
    // SwissNameDictionary does not maintain the enumeration order in property
    // details, so it's a normal Add().
    SwissNameDictionary::add(isolate, dictionary, name, value, details, ptr::null_mut())
}

pub unsafe fn dictionary_add_no_update_next_enumeration_index_isolate_number_dictionary<IsolateT: Copy>(
    isolate: *mut IsolateT,
    dictionary: Handle<NumberDictionary>,
    element: u32,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> DirectHandle<NumberDictionary>
where
    Dictionary<NumberDictionary, NumberDictionaryShape>: Add<
            IsolateT,
            Handle<NumberDictionary>,
            u32,
            NumberDictionaryBaseShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >,
{
    // NumberDictionary does not maintain the enumeration order, so it's
    // a normal Add().
    DirectHandle::from_handle(<Dictionary<NumberDictionary, NumberDictionaryShape> as Add<
        IsolateT,
        Handle<NumberDictionary>,
        u32,
        NumberDictionaryBaseShape,
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        { NumberDictionary::ENTRY_VALUE_INDEX },
        { HAS_DETAILS },
        BaseDictionaryShape<u32>,
        NumberDictionaryShape,
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        { NumberDictionary::ENTRY_DETAILS_INDEX },
    >>::add(isolate, dictionary, element, value, details, entry_out))
}

pub trait Add<
    IsolateT,
    T,
    U,
    V,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: bool,
    W,
    X,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
>: Sized
{
    unsafe fn add(
        isolate: *mut IsolateT,
        dictionary: T,
        key: U,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> T;
}

pub unsafe fn dictionary_update_max_number_key(dictionary: DirectHandle<NumberDictionary>, element: u32) {
    NumberDictionary::update_max_number_key(dictionary.arrow().arrow().arrow(), element, DirectHandle::new());
    NumberDictionary::set_requires_slow_elements(dictionary.arrow().arrow().arrow());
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

pub trait FindEntry<IsolateT, T, const N: i32, const M: i32, const K: bool, U, V>: Sized {
    unsafe fn find_entry(this: *mut Self, isolate: *mut IsolateT, key: T) -> InternalIndex;
}

pub unsafe fn add_to_dictionary_template<IsolateT: Copy, T: Copy, U: Copy>(
    isolate: *mut IsolateT,
    dictionary: Handle<NameDictionary>,
    key: Handle<Name>,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) where
    HashTable<NameDictionary, NameDictionaryShape>: FindEntry<
            IsolateT,
            DirectHandle<Name>,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            T,
        >,
    TaggedSmi: ast::DirectHandle<IsolateT, Smi>,
    FactoryBase<U>: NewAccessorPair + NullValue,
    IsolateT: Factory<U>,
    Dictionary<NameDictionary, NameDictionaryShape>: Add<
            IsolateT,
            Handle<NameDictionary>,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >,
{
    let mut entry = <HashTable<NameDictionary, NameDictionaryShape> as FindEntry<
        IsolateT,
        DirectHandle<Name>,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        BaseNameDictionaryShape,
        T,
    >>::find_entry(
        dictionary.arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
        isolate,
        DirectHandle::from_handle(key),
    );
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
        let value_handle: DirectHandle<Object> = if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            DirectHandle::<Object>::from_direct_handle_smi(
                <TaggedSmi as ast::DirectHandle<IsolateT, Smi>>::direct_handle(value, isolate),
            )
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let pair = DirectHandle::from_handle(<FactoryBase<U> as NewAccessorPair>::new_accessor_pair(
                <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>,
            ));
            set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle::from_handle(dictionary_add_no_update_next_enumeration_index_isolate::<IsolateT>(
            isolate,
            dictionary,
            DirectHandle::from_handle(key),
            value_handle,
            details,
            &raw mut entry,
        ));
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        let _cmp = cmp_eq_impl_tagged(dict.deref(), dictionary.deref());
        rt::check!(_cmp, v8_fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value =
            Dictionary::value_at::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_VALUE_INDEX },
            >(dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(AccessorPair::getter(current_pair.arrow()));
                let existing_setter_index = get_existing_value_index(AccessorPair::setter(current_pair.arrow()));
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
                    Dictionary::details_at_put::<
                        BaseDictionaryShape<DirectHandle<Name>>,
                        NameDictionaryShape,
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        entry,
                        details,
                    );
                    Dictionary::value_at_put::<
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        entry,
                        TaggedObject::from_tagged_impl(value.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.arrow(),
                        TaggedObject::from_tagged_impl(
                            <FactoryBase<U> as NullValue>::null_value(
                                <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.arrow(),
                        TaggedObject::from_tagged_impl(
                            <FactoryBase<U> as NullValue>::null_value(
                                <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>
                            )
                            .deref()
                            .base
                            .base,
                        ),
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
                        let mut details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                            dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            entry,
                        );
                        details = details.set_index(enum_order_computed);
                        Dictionary::details_at_put::<
                            BaseDictionaryShape<DirectHandle<Name>>,
                            NameDictionaryShape,
                            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                            { NameDictionary::ENTRY_DETAILS_INDEX },
                        >(
                            dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            entry,
                            details,
                        );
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
                    Dictionary::details_at_put::<
                        BaseDictionaryShape<DirectHandle<Name>>,
                        NameDictionaryShape,
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        entry,
                        details,
                    );
                    Dictionary::value_at_put::<
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        entry,
                        TaggedObject::from_tagged_impl(value.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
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
                        Dictionary::details_at_put::<
                            BaseDictionaryShape<DirectHandle<Name>>,
                            NameDictionaryShape,
                            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                            { NameDictionary::ENTRY_DETAILS_INDEX },
                        >(
                            dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            entry,
                            details,
                        );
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
                        let existing_get_component_index = get_existing_value_index(AccessorPair::get(
                            current_pair.arrow(),
                            AccessorComponent::ACCESSOR_GETTER,
                        ));
                        let existing_set_component_index = get_existing_value_index(AccessorPair::get(
                            current_pair.arrow(),
                            AccessorComponent::ACCESSOR_SETTER,
                        ));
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
                        let existing_component_index =
                            get_existing_value_index(AccessorPair::get(current_pair.arrow(), component));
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
                        Dictionary::details_at_put::<
                            BaseDictionaryShape<DirectHandle<Name>>,
                            NameDictionaryShape,
                            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                            { NameDictionary::ENTRY_DETAILS_INDEX },
                        >(
                            dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            entry,
                            details,
                        );
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::from_handle(<FactoryBase<U> as NewAccessorPair>::new_accessor_pair(
                    <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>,
                ));
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                Dictionary::details_at_put::<
                    BaseDictionaryShape<DirectHandle<Name>>,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                >(
                    dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details
                );
                Dictionary::value_at_put::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_VALUE_INDEX },
                >(
                    dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                    TaggedObject::from_tagged_impl(pair.deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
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
                    Dictionary::details_at_put::<
                        BaseDictionaryShape<DirectHandle<Name>>,
                        NameDictionaryShape,
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        entry,
                        details,
                    );
                }
            }
        }
    }
}

pub unsafe fn add_to_dictionary_template_number_dictionary<IsolateT: Copy, T: Copy, U: Copy>(
    isolate: *mut IsolateT,
    dictionary: Handle<NumberDictionary>,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) where
    HashTable<NumberDictionary, NumberDictionaryShape>: FindEntry<
            IsolateT,
            u32,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            T,
        >,
    TaggedSmi: ast::DirectHandle<IsolateT, Smi>,
    FactoryBase<U>: NewAccessorPair + NullValue,
    IsolateT: Factory<U>,
    Dictionary<NumberDictionary, NumberDictionaryShape>: Add<
            IsolateT,
            Handle<NumberDictionary>,
            u32,
            NumberDictionaryBaseShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >,
{
    let mut entry = <HashTable<NumberDictionary, NumberDictionaryShape> as FindEntry<
        IsolateT,
        u32,
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
        NumberDictionaryBaseShape,
        T,
    >>::find_entry(
        dictionary.arrow().arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
        isolate,
        key,
    );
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
        let value_handle: DirectHandle<Object> = if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            DirectHandle::<Object>::from_direct_handle_smi(
                <TaggedSmi as ast::DirectHandle<IsolateT, Smi>>::direct_handle(value, isolate),
            )
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let pair = DirectHandle::from_handle(<FactoryBase<U> as NewAccessorPair>::new_accessor_pair(
                <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>,
            ));
            set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = dictionary_add_no_update_next_enumeration_index_isolate_number_dictionary::<IsolateT>(
            isolate,
            dictionary,
            key,
            value_handle,
            details,
            &raw mut entry,
        );
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        let _cmp = cmp_eq_impl_tagged(dict.deref(), dictionary.deref());
        rt::check!(_cmp, v8_fatal, c"*dict == *dictionary");
        dictionary_update_max_number_key(DirectHandle::from_handle(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            Dictionary::<NumberDictionary, NumberDictionaryShape>::details_at_number_dictionary(
                dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 = if IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value =
            Dictionary::value_at::<
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_VALUE_INDEX },
            >(dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(AccessorPair::getter(current_pair.arrow()));
                let existing_setter_index = get_existing_value_index(AccessorPair::setter(current_pair.arrow()));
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
                    Dictionary::details_at_put::<
                        BaseDictionaryShape<u32>,
                        NumberDictionaryShape,
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                        { NumberDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                        entry,
                        details,
                    );
                    Dictionary::value_at_put::<
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                        { NumberDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                        entry,
                        TaggedObject::from_tagged_impl(value.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.arrow(),
                        TaggedObject::from_tagged_impl(
                            <FactoryBase<U> as NullValue>::null_value(
                                <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.arrow(),
                        TaggedObject::from_tagged_impl(
                            <FactoryBase<U> as NullValue>::null_value(
                                <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>
                            )
                            .deref()
                            .base
                            .base,
                        ),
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
                        let mut details =
                            Dictionary::<NumberDictionary, NumberDictionaryShape>::details_at_number_dictionary(
                                dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                                entry,
                            );
                        details = details.set_index(enum_order_computed);
                        Dictionary::details_at_put::<
                            BaseDictionaryShape<u32>,
                            NumberDictionaryShape,
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                            { NumberDictionary::ENTRY_DETAILS_INDEX },
                        >(
                            dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            entry,
                            details,
                        );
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
                    Dictionary::details_at_put::<
                        BaseDictionaryShape<u32>,
                        NumberDictionaryShape,
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                        { NumberDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                        entry,
                        details,
                    );
                    Dictionary::value_at_put::<
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                        { NumberDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                        entry,
                        TaggedObject::from_tagged_impl(value.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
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
                        Dictionary::details_at_put::<
                            BaseDictionaryShape<u32>,
                            NumberDictionaryShape,
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                            { NumberDictionary::ENTRY_DETAILS_INDEX },
                        >(
                            dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            entry,
                            details,
                        );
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
                        let existing_get_component_index = get_existing_value_index(AccessorPair::get(
                            current_pair.arrow(),
                            AccessorComponent::ACCESSOR_GETTER,
                        ));
                        let existing_set_component_index = get_existing_value_index(AccessorPair::get(
                            current_pair.arrow(),
                            AccessorComponent::ACCESSOR_SETTER,
                        ));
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
                        let existing_component_index =
                            get_existing_value_index(AccessorPair::get(current_pair.arrow(), component));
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
                        Dictionary::details_at_put::<
                            BaseDictionaryShape<u32>,
                            NumberDictionaryShape,
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                            { NumberDictionary::ENTRY_DETAILS_INDEX },
                        >(
                            dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            entry,
                            details,
                        );
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::from_handle(<FactoryBase<U> as NewAccessorPair>::new_accessor_pair(
                    <IsolateT as Factory<U>>::factory(isolate) as *mut FactoryBase<U>,
                ));
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                Dictionary::details_at_put::<
                    BaseDictionaryShape<u32>,
                    NumberDictionaryShape,
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                    { NumberDictionary::ENTRY_DETAILS_INDEX },
                >(
                    dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                    entry,
                    details,
                );
                Dictionary::value_at_put::<
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                    { NumberDictionary::ENTRY_VALUE_INDEX },
                >(
                    dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                    entry,
                    TaggedObject::from_tagged_impl(pair.deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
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
                    Dictionary::details_at_put::<
                        BaseDictionaryShape<u32>,
                        NumberDictionaryShape,
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                        { NumberDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        dictionary.arrow().arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                        entry,
                        details,
                    );
                }
            }
        }
    }
}

pub unsafe fn add_to_dictionary_template_swiss_name_dictionary(
    isolate: *mut Isolate,
    dictionary: Handle<SwissNameDictionary>,
    key: Handle<Name>,
    key_index: i32,
    value_kind: ClassBoilerplateValueKind,
    value: TaggedSmi,
) {
    let entry = SwissNameDictionary::find_entry_direct_handle(
        dictionary.arrow().arrow(),
        isolate,
        DirectHandle::<Object>::from_handle_name(key),
    );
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
        let value_handle: DirectHandle<Object> = if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<Smi, TaggedSmi>(value, isolate))
        } else {
            // DCHECK(value_kind == ClassBoilerplate::Getter || value_kind == ClassBoilerplate::Setter || value_kind ==
            //     ClassBoilerplate::AutoAccessor);
            let pair = DirectHandle::from_handle(FactoryBase::<factory::Factory>::new_accessor_pair(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<factory::Factory>));
            set_accessor_placeholder_indices(pair.deref(), value_kind, cast::<Smi, Smi, _, _>(value));
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle::from_handle(dictionary_add_no_update_next_enumeration_index(
            isolate,
            dictionary,
            DirectHandle::from_handle(key),
            value_handle,
            details,
        ));
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        let _cmp = cmp_eq_impl_tagged(dict.deref(), dictionary.deref());
        rt::check!(_cmp, v8_fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if SwissNameDictionary::IS_ORDERED_DICTIONARY_TYPE {
            DUMMY_ENUMERATION_INDEX
        } else {
            SwissNameDictionary::details_at_internal_index(dictionary.arrow().arrow(), entry).dictionary_index()
        };
        let enum_order_computed: i32 = if SwissNameDictionary::IS_ORDERED_DICTIONARY_TYPE || is_elements_dictionary {
            DUMMY_ENUMERATION_INDEX
        } else {
            compute_enumeration_index(key_index)
        };
        let existing_value = SwissNameDictionary::value_at(dictionary.arrow().arrow(), entry);
        if matches!(value_kind, ClassBoilerplateValueKind::Data) {
            // Computed value is a normal method.
            if is_accessor_pair(existing_value) {
                let current_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(existing_value);
                let existing_getter_index = get_existing_value_index(AccessorPair::getter(current_pair.arrow()));
                let existing_setter_index = get_existing_value_index(AccessorPair::setter(current_pair.arrow()));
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
                    SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
                    SwissNameDictionary::value_at_put_internal_index(
                        dictionary.arrow().arrow(),
                        entry,
                        TaggedObject::from_tagged_impl(value.base),
                    );
                } else if existing_getter_index != ACCESSOR_NOT_DEFINED && existing_getter_index < key_index {
                    // DCHECK_LT(key_index, existing_setter_index);
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.arrow(),
                        TaggedObject::from_tagged_impl(
                            FactoryBase::<factory::Factory>::null_value(
                                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != ACCESSOR_NOT_DEFINED && existing_setter_index < key_index {
                    // DCHECK_LT(key_index, existing_getter_index);
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.arrow(),
                        TaggedObject::from_tagged_impl(
                            FactoryBase::<factory::Factory>::null_value(
                                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                            )
                            .deref()
                            .base
                            .base,
                        ),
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
                        let mut details =
                            SwissNameDictionary::details_at_internal_index(dictionary.arrow().arrow(), entry);
                        details = details.set_index(enum_order_computed);
                        SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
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
                    SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
                    SwissNameDictionary::value_at_put_internal_index(
                        dictionary.arrow().arrow(),
                        entry,
                        TaggedObject::from_tagged_impl(value.base),
                    );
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
                        SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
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
                        let existing_get_component_index = get_existing_value_index(AccessorPair::get(
                            current_pair.arrow(),
                            AccessorComponent::ACCESSOR_GETTER,
                        ));
                        let existing_set_component_index = get_existing_value_index(AccessorPair::get(
                            current_pair.arrow(),
                            AccessorComponent::ACCESSOR_SETTER,
                        ));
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
                        let existing_component_index =
                            get_existing_value_index(AccessorPair::get(current_pair.arrow(), component));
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
                        SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
                    }
                }
            } else if !is_smi_object(existing_value) || Smi::to_int(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::from_handle(FactoryBase::<factory::Factory>::new_accessor_pair(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                ));
                set_accessor_placeholder_indices(pair.deref(), value_kind, value);
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Accessor,
                    DONT_ENUM,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    enum_order_existing,
                );
                SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
                SwissNameDictionary::value_at_put_internal_index(
                    dictionary.arrow().arrow(),
                    entry,
                    TaggedObject::from_tagged_impl(pair.deref().base.base),
                );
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
                    SwissNameDictionary::details_at_put_internal_index(dictionary.arrow().arrow(), entry, details);
                }
            }
        }
    }
}

impl<IsolateT: Copy, T: Copy, U: Copy> AddToDictionaryTemplate<NameDictionary, T, U> for *mut IsolateT
where
    HashTable<NameDictionary, NameDictionaryShape>: FindEntry<
            IsolateT,
            DirectHandle<Name>,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            T,
        >,
    TaggedSmi: ast::DirectHandle<IsolateT, Smi>,
    FactoryBase<U>: NewAccessorPair + NullValue,
    IsolateT: Factory<U>,
    Dictionary<NameDictionary, NameDictionaryShape>: Add<
            IsolateT,
            Handle<NameDictionary>,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >,
{
    #[inline(always)]
    unsafe fn add_to_dictionary_template(
        isolate: Self,
        dictionary: Handle<NameDictionary>,
        key: Handle<Name>,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    ) {
        add_to_dictionary_template::<IsolateT, T, U>(isolate, dictionary, key, key_index, value_kind, value)
    }
}

rt::forward!(*mut Isolate as AddToDictionaryTemplate<SwissNameDictionary, (), ()>: add_to_dictionary_template(isolate: Self, dictionary: Handle<SwissNameDictionary>, key: Handle<Name>, key_index: i32, value_kind: ClassBoilerplateValueKind, value: TaggedSmi) = add_to_dictionary_template_swiss_name_dictionary);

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
    pub descriptor_array_template: Handle<DescriptorArray>,
    /// Is either a NameDictionary or SwissNameDictionary.
    pub properties_dictionary_template: Handle<HeapObject>,
    pub elements_dictionary_template: Handle<NumberDictionary>,
    pub computed_properties: Handle<FixedArray>,
    /// This temporary handle is used for storing to descriptor array.
    pub temp_handle: Handle<Object>,
    pub _of: PhantomData<IsolateT>,
}

impl<IsolateT: Copy> ObjectDescriptor<IsolateT> {
    #[inline]
    pub unsafe fn inc_computed_count(this: *mut Self) {
        (*this).computed_count = (*this).computed_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn inc_properties_count(this: *mut Self) {
        (*this).property_count = (*this).property_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn inc_elements_count(this: *mut Self) { (*this).element_count = (*this).element_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn new(property_slack: i32) -> Self {
        Self {
            property_slack,
            property_count: 0,
            next_enumeration_index: PropertyDetails::INITIAL_INDEX,
            element_count: 0,
            computed_count: 0,
            current_computed_index: 0,
            descriptor_array_template: Handle::new(),
            properties_dictionary_template: Handle::new(),
            elements_dictionary_template: Handle::new(),
            computed_properties: Handle::new(),
            temp_handle: Handle::new(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn has_dictionary_properties(this: *const Self) -> bool {
        (*this).computed_count > 0
            || (*this).property_count.wrapping_add((*this).property_slack) > MAX_NUMBER_OF_DESCRIPTORS
    }

    #[inline]
    pub unsafe fn properties_template(this: *const Self) -> Handle<Object> {
        if Self::has_dictionary_properties(this) {
            Handle::<Object>::from_handle((*this).properties_dictionary_template)
        } else {
            cast::<Object, DescriptorArray, _, Handle<Object>>((*this).descriptor_array_template)
        }
    }

    #[inline]
    pub unsafe fn elements_template(this: *const Self) -> Handle<NumberDictionary> {
        (*this).elements_dictionary_template
    }

    #[inline]
    pub unsafe fn computed_properties(this: *const Self) -> Handle<FixedArray> { (*this).computed_properties }

    #[inline]
    pub unsafe fn create_templates<T: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        IsolateT: Factory<T> + RootsTable,
        FactoryBase<T>: factory_base::Isolate<IsolateT>
            + AllocateRawWithImmortalMap
            + factory_base::ReadOnlyRoots
            + NewFixedArray
            + EmptyFixedArray,
        HashTable<NameDictionary, NameDictionaryShape>: Make<IsolateT, NameDictionary>,
        Tagged<DescriptorArray>: modules::Handle<IsolateT, DescriptorArray>,
        HashTable<NumberDictionary, NumberDictionaryShape>: Make<IsolateT, NumberDictionary>,
        TaggedSmi: modules::Handle<IsolateT, Smi>,
    {
        let factory = <IsolateT as Factory<T>>::factory(isolate);
        (*this).descriptor_array_template =
            FactoryBase::<T>::empty_descriptor_array::<IsolateT>(factory as *mut FactoryBase<T>);
        (*this).properties_dictionary_template = Handle::from_handle(FactoryBase::<T>::empty_property_dictionary::<
            IsolateT,
        >(factory as *mut FactoryBase<T>));
        if (*this).property_count != 0 || (*this).computed_count != 0 || (*this).property_slack != 0 {
            if Self::has_dictionary_properties(this) {
                let need_space_for =
                    (*this).property_count.wrapping_add((*this).computed_count).wrapping_add((*this).property_slack);
                (*this).properties_dictionary_template = Handle::from_handle(NameDictionary::make::<IsolateT>(
                    isolate,
                    need_space_for,
                    AllocationType::Old,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                ));
            } else {
                (*this).descriptor_array_template = DescriptorArray::allocate::<IsolateT, T>(
                    isolate,
                    0,
                    (*this).property_count.wrapping_add((*this).property_slack),
                    AllocationType::Old,
                );
            }
        }
        (*this).elements_dictionary_template = if (*this).element_count != 0 || (*this).computed_count != 0 {
            <HashTable<NumberDictionary, NumberDictionaryShape> as Make<IsolateT, NumberDictionary>>::make(
                isolate,
                (*this).element_count.wrapping_add((*this).computed_count) as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            FactoryBase::<T>::empty_slow_element_dictionary::<IsolateT>(factory as *mut FactoryBase<T>)
        };
        (*this).computed_properties = if (*this).computed_count != 0 {
            <FactoryBase<T> as NewFixedArray>::new_fixed_array(
                factory as *mut FactoryBase<T>,
                (*this).computed_count as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
        } else {
            <FactoryBase<T> as EmptyFixedArray>::empty_fixed_array(factory as *mut FactoryBase<T>)
        };
        (*this).temp_handle =
            Handle::from_handle(<TaggedSmi as modules::Handle<IsolateT, Smi>>::handle(Smi::zero(), isolate));
    }

    #[inline]
    pub unsafe fn add_constant(
        this: *mut Self,
        isolate: *mut IsolateT,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attribs: PropertyAttributes,
    ) where
        Dictionary<NameDictionary, NameDictionaryShape>: Add<
                IsolateT,
                Handle<NameDictionary>,
                DirectHandle<Name>,
                BaseNameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >,
    {
        let is_accessor = is_accessor_info(value.deref_object());
        // DCHECK(!IsAccessorPair(*value));
        if Self::has_dictionary_properties(this) {
            let kind: PropertyKind = if is_accessor { PropertyKind::Accessor } else { PropertyKind::Data };
            let enum_order = (*this).next_enumeration_index;
            (*this).next_enumeration_index = enum_order.wrapping_add(1);
            let details = PropertyDetails::with_kind(kind, attribs, PropertyCellType::NO_CELL, enum_order);
            (*this).properties_dictionary_template =
                Handle::from_handle(dictionary_add_no_update_next_enumeration_index_isolate::<IsolateT>(
                    isolate,
                    Self::properties_dictionary_template(this),
                    name,
                    value,
                    details,
                    ptr::null_mut(),
                ));
        } else {
            let mut d: Descriptor = if is_accessor {
                Descriptor::accessor_constant(name, value, attribs)
            } else {
                Descriptor::data_constant(name, value, attribs)
            };
            DescriptorArray::append((*this).descriptor_array_template.arrow().arrow(), &raw mut d);
        }
    }

    #[inline]
    pub unsafe fn add_named_property<T: Copy, U: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        name: Handle<Name>,
        value_kind: ClassBoilerplateValueKind,
        value_index: i32,
    ) where
        HashTable<NameDictionary, NameDictionaryShape>: FindEntry<
                IsolateT,
                DirectHandle<Name>,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                BaseNameDictionaryShape,
                T,
            >,
        TaggedSmi: ast::DirectHandle<IsolateT, Smi>,
        FactoryBase<U>: NewAccessorPair + NullValue,
        IsolateT: Factory<U>,
        Dictionary<NameDictionary, NameDictionaryShape>: Add<
                IsolateT,
                Handle<NameDictionary>,
                DirectHandle<Name>,
                BaseNameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >,
    {
        let value = Smi::from_int(value_index);
        if Self::has_dictionary_properties(this) {
            Self::update_next_enumeration_index(this, value_index);
            add_to_dictionary_template::<IsolateT, T, U>(
                isolate,
                Self::properties_dictionary_template(this),
                name,
                value_index,
                value_kind,
                value,
            );
        } else {
            Handle::<Object>::patch_value_object(
                &raw mut (*this).temp_handle,
                TaggedObject::from_tagged_impl(value.base),
            );
            add_to_descriptor_array_template::<_, U>(
                isolate,
                DirectHandle::from_handle((*this).descriptor_array_template),
                DirectHandle::from_handle(name),
                value_kind,
                DirectHandle::from_handle((*this).temp_handle),
            );
        }
    }

    #[inline]
    pub unsafe fn add_indexed_property<T: Copy, U: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        element: u32,
        value_kind: ClassBoilerplateValueKind,
        value_index: i32,
    ) where
        HashTable<NumberDictionary, NumberDictionaryShape>: FindEntry<
                IsolateT,
                u32,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
                NumberDictionaryBaseShape,
                T,
            >,
        TaggedSmi: ast::DirectHandle<IsolateT, Smi>,
        FactoryBase<U>: NewAccessorPair + NullValue,
        IsolateT: Factory<U>,
        Dictionary<NumberDictionary, NumberDictionaryShape>: Add<
                IsolateT,
                Handle<NumberDictionary>,
                u32,
                NumberDictionaryBaseShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >,
    {
        let value = Smi::from_int(value_index);
        add_to_dictionary_template_number_dictionary::<IsolateT, T, U>(
            isolate,
            (*this).elements_dictionary_template,
            element,
            value_index,
            value_kind,
            value,
        );
    }

    #[inline]
    pub unsafe fn add_computed(this: *mut Self, value_kind: ClassBoilerplateValueKind, key_index: i32) {
        let value_index = key_index.wrapping_add(1);
        Self::update_next_enumeration_index(this, value_index);
        let flags = encode_computed_entry(value_kind, key_index as u32);
        <TaggedArrayBase<FixedArray, Object>>::set(
            (*this).computed_properties.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            {
                let v = (*this).current_computed_index;
                (*this).current_computed_index = v.wrapping_add(1);
                v
            },
            Smi::from_int(flags),
        );
    }

    #[inline]
    pub unsafe fn update_next_enumeration_index(this: *mut Self, value_index: i32) {
        let current_index = compute_enumeration_index(value_index);
        // DCHECK_LE(next_enumeration_index, current_index);
        (*this).next_enumeration_index = current_index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self, isolate: *mut IsolateT) {
        if Self::has_dictionary_properties(this) {
            // DCHECK_EQ(current_computed_index, computed_properties->ulength().value());
            if !false {
                BaseNameDictionary::set_next_enumeration_index(
                    Self::properties_dictionary_template(this).arrow().arrow()
                        as *mut BaseNameDictionary<NameDictionary, NameDictionaryShape>,
                    (*this).next_enumeration_index,
                );
            }
            // DCHECK(descriptor_array_template->IsSortedNoDuplicates());
        }
    }

    #[inline]
    pub unsafe fn properties_dictionary_template(this: *const Self) -> Handle<NameDictionary> {
        cast::<NameDictionary, HeapObject, _, _>((*this).properties_dictionary_template)
    }
}

pub trait Make<IsolateT, Derived>: Sized {
    unsafe fn make(
        isolate: *mut IsolateT,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived>;
}

pub trait AddToDictionaryTemplate<Dictionary, T, U>: Sized {
    unsafe fn add_to_dictionary_template(
        isolate: Self,
        dictionary: Handle<Dictionary>,
        key: Handle<Name>,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    );
}

impl ClassBoilerplate {
    pub unsafe fn add_to_properties_template<IsolateT: Copy, PropertyDict: Copy, T: Copy, U: Copy>(
        isolate: *mut IsolateT,
        dictionary: Handle<PropertyDict>,
        name: Handle<Name>,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    ) where
        *mut IsolateT: AddToDictionaryTemplate<PropertyDict, T, U>,
    {
        <*mut IsolateT as AddToDictionaryTemplate<PropertyDict, T, U>>::add_to_dictionary_template(
            isolate, dictionary, name, key_index, value_kind, value,
        );
    }

    pub unsafe fn add_to_elements_template<IsolateT: Copy, T: Copy, U: Copy>(
        isolate: *mut IsolateT,
        dictionary: Handle<NumberDictionary>,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplateValueKind,
        value: TaggedSmi,
    ) where
        HashTable<NumberDictionary, NumberDictionaryShape>: FindEntry<
                IsolateT,
                u32,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
                NumberDictionaryBaseShape,
                T,
            >,
        TaggedSmi: ast::DirectHandle<IsolateT, Smi>,
        FactoryBase<U>: NewAccessorPair + NullValue,
        IsolateT: Factory<U>,
        Dictionary<NumberDictionary, NumberDictionaryShape>: Add<
                IsolateT,
                Handle<NumberDictionary>,
                u32,
                NumberDictionaryBaseShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >,
    {
        add_to_dictionary_template_number_dictionary::<IsolateT, T, U>(
            isolate, dictionary, key, key_index, value_kind, value,
        );
    }

    pub unsafe fn make_isolate(
        isolate: *mut Isolate,
        expr: *mut ClassLiteral,
        allocation: AllocationType,
    ) -> Handle<Self> {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let factory = Isolate::factory(isolate);
        let mut static_desc = ObjectDescriptor::<Isolate>::new(Self::MINIMUM_CLASS_PROPERTIES_COUNT);
        let mut instance_desc = ObjectDescriptor::<Isolate>::new(Self::MINIMUM_PROTOTYPE_PROPERTIES_COUNT);
        let mut i: i32 = 0;
        while i < ZoneList::length(ClassLiteral::public_members(expr)) {
            let property = *ZoneList::at(ClassLiteral::public_members(expr), i);
            let desc: *mut ObjectDescriptor<Isolate> =
                if ClassLiteralProperty::is_static(property) { &raw mut static_desc } else { &raw mut instance_desc };
            if (*property).base.is_computed_name() {
                if !matches!(ClassLiteralProperty::kind(property), ClassLiteralPropertyKind::FIELD) {
                    ObjectDescriptor::inc_computed_count(desc);
                }
            } else if Literal::is_property_name(AstNode::as_literal_mut((*property).base.key() as *mut AstNode)) {
                ObjectDescriptor::inc_properties_count(desc);
            } else {
                ObjectDescriptor::inc_elements_count(desc);
            }
            i += 1;
        }
        //
        // Initialize class object template.
        //
        ObjectDescriptor::<Isolate>::create_templates::<factory::Factory>(&raw mut static_desc, isolate);
        // Add length_accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<Isolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<factory::Factory>::length_string(
                factory as *mut FactoryBase<factory::Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(factory::Factory::function_length_accessor(factory)),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<Isolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<factory::Factory>::name_string(
                factory as *mut FactoryBase<factory::Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(factory::Factory::function_name_accessor(factory)),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        ObjectDescriptor::<Isolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<factory::Factory>::prototype_string(
                factory as *mut FactoryBase<factory::Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(factory::Factory::function_prototype_accessor(factory)),
            attribs,
        );
        let class_positions = DirectHandle::from_handle(FactoryBase::new_class_positions::<Isolate>(
            factory as *mut FactoryBase<factory::Factory>,
            ClassLiteral::start_position(expr),
            ClassLiteral::end_position(expr),
        ));
        ObjectDescriptor::<Isolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_symbol(FactoryBase::class_positions_symbol::<Isolate>(
                factory as *mut FactoryBase<factory::Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_class_positions(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        ObjectDescriptor::<Isolate>::create_templates::<factory::Factory>(&raw mut instance_desc, isolate);
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(Self::CONSTRUCTOR_ARGUMENT_INDEX as i32).base),
            isolate,
        );
        ObjectDescriptor::<Isolate>::add_constant(
            &raw mut instance_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<factory::Factory>::constructor_string(
                factory as *mut FactoryBase<factory::Factory>,
            )),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::FIRST_DYNAMIC_ARGUMENT_INDEX as i32;
        let mut i: i32 = 0;
        while i < ZoneList::length(ClassLiteral::public_members(expr)) {
            'next: {
                let property = *ZoneList::at(ClassLiteral::public_members(expr), i);
                let mut value_kind = ClassBoilerplateValueKind::Data;
                let value_index = dynamic_argument_index;
                match ClassLiteralProperty::kind(property) {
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
                        if (*property).base.is_computed_name() {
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
                let desc: *mut ObjectDescriptor<Isolate> = if ClassLiteralProperty::is_static(property) {
                    &raw mut static_desc
                } else {
                    &raw mut instance_desc
                };
                if (*property).base.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2); // Computed name and value indices.
                    ObjectDescriptor::add_computed(desc, value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = AstNode::as_literal_mut((*property).base.key() as *mut AstNode);
                let mut index: u32 = 0;
                if Literal::as_array_index(key_literal, &raw mut index) {
                    ObjectDescriptor::<Isolate>::add_indexed_property::<NumberDictionaryBaseShape, factory::Factory>(
                        desc,
                        isolate,
                        index,
                        value_kind,
                        value_index,
                    );
                } else {
                    let name =
                        Handle::<String>::from_handle(AstRawString::string(Literal::as_raw_property_name(key_literal)));
                    // DCHECK(is_internalized_string(*name));
                    ObjectDescriptor::<Isolate>::add_named_property::<BaseNameDictionaryShape, factory::Factory>(
                        desc,
                        isolate,
                        Handle::from_handle(name),
                        value_kind,
                        value_index,
                    );
                }
            }
            i += 1;
        }
        ObjectDescriptor::finalize(&raw mut static_desc, isolate);
        ObjectDescriptor::finalize(&raw mut instance_desc, isolate);
        let result = indirect_handle_with_isolate(
            FactoryBase::make_with_allocation_number_dictionary::<Isolate>(
                factory as *mut FactoryBase<factory::Factory>,
                allocation,
                &raw mut dynamic_argument_index,
                &mut ObjectDescriptor::properties_template(&raw const static_desc),
                &mut ObjectDescriptor::elements_template(&raw const static_desc),
                &mut ObjectDescriptor::computed_properties(&raw const static_desc),
                &mut ObjectDescriptor::properties_template(&raw const instance_desc),
                &mut ObjectDescriptor::elements_template(&raw const instance_desc),
                &mut ObjectDescriptor::computed_properties(&raw const instance_desc),
            ),
            isolate,
        );
        HandleScope::close_and_escape::<_, Tagged<Self>>(&raw mut scope, result)
    }

    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        expr: *mut ClassLiteral,
        allocation: AllocationType,
    ) -> Handle<Self> {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        rt::object!(scope = LocalHandleScope::construct(isolate));
        let factory = LocalIsolate::factory(isolate);
        let mut static_desc = ObjectDescriptor::<LocalIsolate>::new(Self::MINIMUM_CLASS_PROPERTIES_COUNT);
        let mut instance_desc = ObjectDescriptor::<LocalIsolate>::new(Self::MINIMUM_PROTOTYPE_PROPERTIES_COUNT);
        let mut i: i32 = 0;
        while i < ZoneList::length(ClassLiteral::public_members(expr)) {
            let property = *ZoneList::at(ClassLiteral::public_members(expr), i);
            let desc: *mut ObjectDescriptor<LocalIsolate> =
                if ClassLiteralProperty::is_static(property) { &raw mut static_desc } else { &raw mut instance_desc };
            if (*property).base.is_computed_name() {
                if !matches!(ClassLiteralProperty::kind(property), ClassLiteralPropertyKind::FIELD) {
                    ObjectDescriptor::inc_computed_count(desc);
                }
            } else if Literal::is_property_name(AstNode::as_literal_mut((*property).base.key() as *mut AstNode)) {
                ObjectDescriptor::inc_properties_count(desc);
            } else {
                ObjectDescriptor::inc_elements_count(desc);
            }
            i += 1;
        }
        //
        // Initialize class object template.
        //
        ObjectDescriptor::<LocalIsolate>::create_templates::<LocalFactory>(&raw mut static_desc, isolate);
        // Add length_accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<LocalIsolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<LocalFactory>::length_string(
                factory as *mut FactoryBase<LocalFactory>,
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(LocalFactory::function_length_accessor(factory)),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<LocalIsolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<LocalFactory>::name_string(
                factory as *mut FactoryBase<LocalFactory>,
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(LocalFactory::function_name_accessor(factory)),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        ObjectDescriptor::<LocalIsolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<LocalFactory>::prototype_string(
                factory as *mut FactoryBase<LocalFactory>,
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(LocalFactory::function_prototype_accessor(
                factory,
            )),
            attribs,
        );
        let class_positions = DirectHandle::from_handle(FactoryBase::new_class_positions::<LocalIsolate>(
            factory as *mut FactoryBase<LocalFactory>,
            ClassLiteral::start_position(expr),
            ClassLiteral::end_position(expr),
        ));
        ObjectDescriptor::<LocalIsolate>::add_constant(
            &raw mut static_desc,
            isolate,
            DirectHandle::from_handle_symbol(FactoryBase::class_positions_symbol::<LocalIsolate>(
                factory as *mut FactoryBase<LocalFactory>,
            )),
            DirectHandle::<Object>::from_direct_handle_class_positions(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        ObjectDescriptor::<LocalIsolate>::create_templates::<LocalFactory>(&raw mut instance_desc, isolate);
        let value = DirectHandle::<Object>::with_object_local_isolate::<TaggedObject>(
            TaggedObject::from_tagged_impl(Smi::from_int(Self::CONSTRUCTOR_ARGUMENT_INDEX as i32).base),
            isolate,
        );
        ObjectDescriptor::<LocalIsolate>::add_constant(
            &raw mut instance_desc,
            isolate,
            DirectHandle::from_handle_internalized_string(FactoryBase::<LocalFactory>::constructor_string(
                factory as *mut FactoryBase<LocalFactory>,
            )),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::FIRST_DYNAMIC_ARGUMENT_INDEX as i32;
        let mut i: i32 = 0;
        while i < ZoneList::length(ClassLiteral::public_members(expr)) {
            'next: {
                let property = *ZoneList::at(ClassLiteral::public_members(expr), i);
                let mut value_kind = ClassBoilerplateValueKind::Data;
                let value_index = dynamic_argument_index;
                match ClassLiteralProperty::kind(property) {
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
                        if (*property).base.is_computed_name() {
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
                let desc: *mut ObjectDescriptor<LocalIsolate> = if ClassLiteralProperty::is_static(property) {
                    &raw mut static_desc
                } else {
                    &raw mut instance_desc
                };
                if (*property).base.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2); // Computed name and value indices.
                    ObjectDescriptor::add_computed(desc, value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = AstNode::as_literal_mut((*property).base.key() as *mut AstNode);
                let mut index: u32 = 0;
                if Literal::as_array_index(key_literal, &raw mut index) {
                    ObjectDescriptor::<LocalIsolate>::add_indexed_property::<(), LocalFactory>(
                        desc,
                        isolate,
                        index,
                        value_kind,
                        value_index,
                    );
                } else {
                    let name =
                        Handle::<String>::from_handle(AstRawString::string(Literal::as_raw_property_name(key_literal)));
                    // DCHECK(is_internalized_string(*name));
                    ObjectDescriptor::<LocalIsolate>::add_named_property::<(), LocalFactory>(
                        desc,
                        isolate,
                        Handle::from_handle(name),
                        value_kind,
                        value_index,
                    );
                }
            }
            i += 1;
        }
        ObjectDescriptor::finalize(&raw mut static_desc, isolate);
        ObjectDescriptor::finalize(&raw mut instance_desc, isolate);
        let result = indirect_handle_with_isolate_local_isolate(
            FactoryBase::make_with_allocation_number_dictionary::<LocalIsolate>(
                factory as *mut FactoryBase<LocalFactory>,
                allocation,
                &raw mut dynamic_argument_index,
                &mut ObjectDescriptor::properties_template(&raw const static_desc),
                &mut ObjectDescriptor::elements_template(&raw const static_desc),
                &mut ObjectDescriptor::computed_properties(&raw const static_desc),
                &mut ObjectDescriptor::properties_template(&raw const instance_desc),
                &mut ObjectDescriptor::elements_template(&raw const instance_desc),
                &mut ObjectDescriptor::computed_properties(&raw const instance_desc),
            ),
            isolate,
        );
        LocalHandleScope::close_and_escape::<_, Tagged<Self>>(scope, result)
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClassBoilerplate as bytecode_generator::Make<Isolate>: make(isolate: *mut Isolate, expr: *mut ClassLiteral, allocation: AllocationType) -> Handle<ClassBoilerplate> = Self::make_isolate);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClassBoilerplate as bytecode_generator::Make<LocalIsolate>: make(isolate: *mut LocalIsolate, expr: *mut ClassLiteral, allocation: AllocationType) -> Handle<ClassBoilerplate> = Self::make_local_isolate);

impl ArrayBoilerplateDescription {
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut ostream) {
        print_brief(
            print_str(
                print_str(print_str(os, c" ".as_ptr()), elements_kind_to_string(Self::elements_kind(this))),
                c", ".as_ptr(),
            ),
            &Brief::new(Self::constant_elements(this).base.base),
        );
    }
}

impl RegExpBoilerplateDescription {
    /// Dispatched behavior.
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut ostream) {
        // Note: keep boilerplate layout synced with JSRegExp layout.
        const { assert!(offset_of!(JSRegExp, data) == JSObject::HEADER_SIZE as usize) };
        const { assert!(offset_of!(JSRegExp, flags) == offset_of!(JSRegExp, data) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::HEADER_SIZE as usize == offset_of!(JSRegExp, flags) + TAGGED_SIZE as usize) };
        let isolate = get_current_isolate_for_sandbox();
        ostream::shl_i32(
            print_str(
                print_brief(print_str(os, c" ".as_ptr()), &Brief::new(Self::data(this, isolate).base.base)),
                c", ".as_ptr(),
            ),
            Self::flags(this),
        );
    }
}
