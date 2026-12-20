// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/literal-objects-inl.h, src/objects/literal-objects.cc, src/objects/literal-objects.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::ast::ast::{AstNode, ClassLiteral, ClassLiteralProperty, Literal};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BitField_ValueKind_0_2, BitField_u32_2_29};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AllocationHint, AllocationType, ReleaseStoreTag, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kReleaseStore,
};
use crate::src::copies::base::logging::{CmpEQImpl_0648, CmpEQImpl_617b, CmpEQImpl_8239, CmpLEImpl_u32_u32};
use crate::src::copies::lib::__optional::optional::optional_DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_AccessorPair, DirectHandle_ClassPositions, DirectHandle_DescriptorArray, DirectHandle_JSObject,
    DirectHandle_Name, DirectHandle_NameDictionary, DirectHandle_NumberDictionary, DirectHandle_Object,
    DirectHandle_SwissNameDictionary, HandleScope, Handle_ClassBoilerplate, Handle_DescriptorArray, Handle_FixedArray,
    Handle_HeapObject, Handle_Name, Handle_NameDictionary, Handle_NumberDictionary, Handle_Object,
    Handle_ObjectBoilerplateDescription, Handle_String_, Handle_SwissNameDictionary, direct_handle_Smi,
    direct_handle_Smi_LocalIsolate_ptr, handle_Smi, handle_Smi_LocalIsolate_ptr, indirect_handle_ClassBoilerplate,
    indirect_handle_ClassBoilerplate_LocalIsolate_ptr,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::casting::{
    Cast_0b4f, Cast_6834, Cast_AccessorPair_Object_Tagged, Cast_NameDictionary_HeapObject_Handle,
    Cast_Object_DescriptorArray_Handle, Cast_Smi_Object_Tagged, Cast_Smi_Smi_Tagged,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6, Dictionary_NumberDictionary_34b2,
    NameDictionary, NumberDictionary,
};
use crate::src::objects::elements_kind::{ElementsKind, ElementsKindToString};
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_bc34};
use crate::src::objects::hash_table::{HashTable_NameDictionary_bcd9, HashTable_NumberDictionary_b611};
use crate::src::objects::heap_object::{AllocationWitness, IsAccessorInfo, IsAccessorPair};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    ACCESSOR_GETTER, ACCESSOR_SETTER, AccessorComponent, Brief, UPDATE_WRITE_BARRIER, op_shl,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, PropertyAttributes, PropertyDetails, PropertyKind, READ_ONLY, kMaxNumberOfDescriptors,
    property_cell_type, property_kind,
};
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::{AccessorPair, Struct};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    Tagged_AccessorPair, Tagged_ClosureFeedbackCellArray, Tagged_Context, Tagged_FixedArray, Tagged_FixedArrayBase,
    Tagged_MaybeObject, Tagged_Object, Tagged_ObjectBoilerplateDescription, Tagged_RegExpData, Tagged_Smi, Tagged_a697,
};
use crate::src::objects::tagged_field::{
    TaggedMember_ClosureFeedbackCellArray, TaggedMember_Context, TaggedMember_FixedArray, TaggedMember_FixedArrayBase,
    TaggedMember_Object, TaggedMember_ObjectBoilerplateDescription, TaggedMember_Smi,
};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};
use crate::src::sandbox::trusted_pointer::TrustedPointerMember_RegExpData_7_7;
use crate::src::zone::zone_list::ZoneList_ClassLiteralProperty_ptr;
use std::mem::offset_of;

impl ObjectBoilerplateDescription {
    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        boilerplate: u32,
        backing_store_size: u32,
        allocation: AllocationType,
    ) -> Handle_ObjectBoilerplateDescription {
        let capacity: u32 = boilerplate.wrapping_mul(Self::kElementsPerEntry as u32);
        let _cmp = CmpLEImpl_u32_u32(capacity, TaggedArrayBase_bc34::kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_6834(
            TaggedArrayBase_bc34::Allocate_Isolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_flags(result.op_arrow().op_arrow(), 0);
        Self::set_backing_store_size(result.op_arrow().op_arrow(), backing_store_size as i32);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bc34::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_bc34)
                .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        boilerplate: u32,
        backing_store_size: u32,
        allocation: AllocationType,
    ) -> Handle_ObjectBoilerplateDescription {
        let capacity: u32 = boilerplate.wrapping_mul(Self::kElementsPerEntry as u32);
        let _cmp = CmpLEImpl_u32_u32(capacity, TaggedArrayBase_bc34::kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_6834(
            TaggedArrayBase_bc34::Allocate_LocalIsolate(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_flags(result.op_arrow().op_arrow(), 0);
        Self::set_backing_store_size(result.op_arrow().op_arrow(), backing_store_size as i32);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bc34::RawFieldOfFirstElement(result.op_deref().op_arrow() as *const TaggedArrayBase_bc34)
                .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(ReadOnlyRoots::new_LocalIsolate_ptr(isolate).undefined_value()),
            capacity as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn backing_store_size(this: *const Self) -> i32 { (*this).backing_store_size_.load().value() }

    #[inline]
    pub unsafe fn set_backing_store_size(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).backing_store_size_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_.load().value() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).flags_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn name(this: *const Self, index: i32) -> Tagged_a697 {
        Cast_0b4f(
            TaggedArrayBase_bc34::get(this as *const TaggedArrayBase_bc34, Self::NameIndex(index) as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: i32) -> Tagged_Object {
        TaggedArrayBase_bc34::get(this as *const TaggedArrayBase_bc34, Self::ValueIndex(index) as u32)
    }

    #[inline]
    pub unsafe fn set_key_value(this: *mut Self, index: i32, key: Tagged_a697, value: Tagged_Object) {
        TaggedArrayBase_bc34::set(
            this as *mut TaggedArrayBase_bc34,
            Self::NameIndex(index) as u32,
            key.base,
            TaggedArrayBase_bc34::kDefaultMode,
        );
        TaggedArrayBase_bc34::set(
            this as *mut TaggedArrayBase_bc34,
            Self::ValueIndex(index) as u32,
            value,
            TaggedArrayBase_bc34::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_bc34::set(
            this as *mut TaggedArrayBase_bc34,
            Self::ValueIndex(index) as u32,
            value,
            TaggedArrayBase_bc34::kDefaultMode,
        );
    }

    // TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn boilerplate_properties_count(this: *const Self) -> i32 {
        let cap = *SafeHeapObjectSize::base_value_a903e(&mut TaggedArrayBase_bc34::capacity(
            this as *const TaggedArrayBase_bc34,
        ));
        (cap / Self::kElementsPerEntry as u32) as i32
    }
}

impl ClassBoilerplate {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        arguments_count: i32,
        static_properties_template: Tagged_Object,
        static_elements_template: Tagged_Object,
        static_computed_properties: Tagged_FixedArray,
        instance_properties_template: Tagged_Object,
        instance_elements_template: Tagged_Object,
        instance_computed_properties: Tagged_FixedArray,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).class_boilerplate_map());
        TaggedMember_Smi::ctor(&raw mut (*this).arguments_count_, Smi::FromInt(arguments_count));
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(
            &raw mut (*this).static_properties_template_,
            witness,
            static_properties_template,
        );
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(
            &raw mut (*this).static_elements_template_,
            witness,
            static_elements_template,
        );
        TaggedMember_FixedArray::ctor(
            &raw mut (*this).static_computed_properties_,
            witness,
            static_computed_properties,
        );
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(
            &raw mut (*this).instance_properties_template_,
            witness,
            instance_properties_template,
        );
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(
            &raw mut (*this).instance_elements_template_,
            witness,
            instance_elements_template,
        );
        TaggedMember_FixedArray::ctor(
            &raw mut (*this).instance_computed_properties_,
            witness,
            instance_computed_properties,
        );
    }

    #[inline]
    pub unsafe fn static_properties_template(this: *const Self) -> Tagged_Object {
        (*this).static_properties_template_.load()
    }

    #[inline]
    pub unsafe fn static_elements_template(this: *const Self) -> Tagged_Object {
        (*this).static_elements_template_.load()
    }

    #[inline]
    pub unsafe fn static_computed_properties(this: *const Self) -> Tagged_FixedArray {
        (*this).static_computed_properties_.load()
    }

    #[inline]
    pub unsafe fn instance_properties_template(this: *const Self) -> Tagged_Object {
        (*this).instance_properties_template_.load()
    }

    #[inline]
    pub unsafe fn instance_elements_template(this: *const Self) -> Tagged_Object {
        (*this).instance_elements_template_.load()
    }

    #[inline]
    pub unsafe fn instance_computed_properties(this: *const Self) -> Tagged_FixedArray {
        (*this).instance_computed_properties_.load()
    }
}

impl ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        elements_kind: ElementsKind,
        constant_values: Tagged_FixedArrayBase,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).array_boilerplate_description_map());
        TaggedMember_Smi::ctor(&raw mut (*this).flags_, Smi::FromInt(elements_kind as i32));
        TaggedMember_FixedArrayBase::ctor(&raw mut (*this).constant_elements_, witness, constant_values);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Tagged_Smi { (*this).flags_.load() }

    #[inline]
    pub unsafe fn constant_elements(this: *const Self) -> Tagged_FixedArrayBase { (*this).constant_elements_.load() }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { Self::flags(this).value() as ElementsKind }
}

impl RegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, data: Tagged_RegExpData, flags: Tagged_Smi) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).regexp_boilerplate_description_map());
        TrustedPointerMember_RegExpData_7_7::ctor(&raw mut (*this).data_, witness, data);
        TaggedMember_Smi::ctor(&raw mut (*this).flags_, flags);
    }

    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_RegExpData {
        TrustedPointerMember_RegExpData_7_7::load(&raw const (*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_.load().value() }
}

impl PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        boilerplate_description: Tagged_ObjectBoilerplateDescription,
        closure_feedback_cell_array: Tagged_ClosureFeedbackCellArray,
        context: Tagged_Context,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).prototype_shared_closure_info_map());
        TaggedMember_ObjectBoilerplateDescription::ctor(
            &raw mut (*this).boilerplate_description_,
            witness,
            boilerplate_description,
        );
        TaggedMember_ClosureFeedbackCellArray::ctor(
            &raw mut (*this).closure_feedback_cell_array_,
            witness,
            closure_feedback_cell_array,
        );
        TaggedMember_Context::ctor(&raw mut (*this).context_, witness, context);
    }

    #[inline]
    pub unsafe fn boilerplate_description(this: *const Self) -> Tagged_ObjectBoilerplateDescription {
        (*this).boilerplate_description_.load()
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(this: *const Self) -> Tagged_ClosureFeedbackCellArray {
        (*this).closure_feedback_cell_array_.load()
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged_Context { (*this).context_.load() }
}

// The enumeration order index in the property details is unused if they are
// stored in a SwissNameDictionary or NumberDictionary (because they handle
// property ordering differently). We then use this dummy value instead.
pub const kDummyEnumerationIndex: i32 = 0;

#[inline]
pub unsafe fn EncodeComputedEntry(value_kind: ClassBoilerplate_ValueKind, key_index: u32) -> i32 {
    let flags = (BitField_ValueKind_0_2::encode(value_kind) | BitField_u32_2_29::encode(key_index)) as i32;
    flags
}

pub unsafe fn SetAccessorPlaceholderIndices(
    pair: Tagged_AccessorPair,
    value_kind: ClassBoilerplate_ValueKind,
    index: Tagged_Smi,
) {
    match value_kind {
        ClassBoilerplate::kGetter => {
            AccessorPair::set_getter(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(index.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplate::kSetter => {
            AccessorPair::set_setter(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(index.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplate::kAutoAccessor => {
            // Auto-accessor set the pair of consecutive indices in a single call.
            AccessorPair::set_getter(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(index.base),
                UPDATE_WRITE_BARRIER,
            );
            AccessorPair::set_setter(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(index.base)).wrapping_add(1)).base,
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

pub unsafe fn SetAccessorPlaceholderIndices_ReleaseStoreTag(
    pair: Tagged_AccessorPair,
    value_kind: ClassBoilerplate_ValueKind,
    index: Tagged_Smi,
    tag: ReleaseStoreTag,
) {
    match value_kind {
        ClassBoilerplate::kGetter => {
            AccessorPair::set_getter_ReleaseStoreTag(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(index.base),
                tag,
                UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplate::kSetter => {
            AccessorPair::set_setter_ReleaseStoreTag(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(index.base),
                tag,
                UPDATE_WRITE_BARRIER,
            );
        }
        ClassBoilerplate::kAutoAccessor => {
            // Auto-accessor set the pair of consecutive indices in a single call.
            AccessorPair::set_getter_ReleaseStoreTag(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(index.base),
                tag,
                UPDATE_WRITE_BARRIER,
            );
            AccessorPair::set_setter_ReleaseStoreTag(
                pair.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(index.base)).wrapping_add(1)).base,
                ),
                tag,
                UPDATE_WRITE_BARRIER,
            );
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

pub unsafe fn AddToDescriptorArrayTemplate_Isolate(
    isolate: *mut Isolate,
    descriptor_array_template: DirectHandle_DescriptorArray,
    name: DirectHandle_Name,
    value_kind: ClassBoilerplate_ValueKind,
    value: DirectHandle_Object,
) {
    let entry = DescriptorArray::Search(
        descriptor_array_template.op_arrow().op_arrow().op_arrow(),
        name.op_deref(),
        DescriptorArray::number_of_descriptors(descriptor_array_template.op_arrow().op_arrow().op_arrow()) as i32,
        false,
    );
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        let mut d = rt::room!(Descriptor);
        Descriptor::ctor(&raw mut d);
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            d = Descriptor::DataConstant(name, value, DONT_ENUM);
        } else {
            let mut pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
            );
            d = Descriptor::AccessorConstant(name, DirectHandle_Object::new_AccessorPair(pair), DONT_ENUM);
        }
        DescriptorArray::Append(descriptor_array_template.op_arrow().op_arrow().op_arrow(), &raw mut d);
    } else {
        let sorted_index: i32 =
            DescriptorArray::GetDetails(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry).pointer();
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            let mut d = Descriptor::DataConstant(name, value, DONT_ENUM);
            Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
            DescriptorArray::Set(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry, &raw mut d);
        } else {
            let raw_accessor =
                DescriptorArray::GetStrongValue(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry);
            let mut pair = Tagged_AccessorPair::new();
            if IsAccessorPair(raw_accessor) {
                pair = Cast_AccessorPair_Object_Tagged(raw_accessor, SourceLocation::CurrentIfDebug());
            } else {
                let new_pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
                let mut d =
                    Descriptor::AccessorConstant(name, DirectHandle_Object::new_AccessorPair(new_pair), DONT_ENUM);
                Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
                DescriptorArray::Set(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry, &raw mut d);
                pair = new_pair.op_deref();
            }
            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                pair,
                value_kind,
                Cast_Smi_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                kReleaseStore,
            );
        }
    }
}

pub unsafe fn AddToDescriptorArrayTemplate_LocalIsolate(
    isolate: *mut LocalIsolate,
    descriptor_array_template: DirectHandle_DescriptorArray,
    name: DirectHandle_Name,
    value_kind: ClassBoilerplate_ValueKind,
    value: DirectHandle_Object,
) {
    let entry = DescriptorArray::Search(
        descriptor_array_template.op_arrow().op_arrow().op_arrow(),
        name.op_deref(),
        DescriptorArray::number_of_descriptors(descriptor_array_template.op_arrow().op_arrow().op_arrow()) as i32,
        false,
    );
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        let mut d = rt::room!(Descriptor);
        Descriptor::ctor(&raw mut d);
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            d = Descriptor::DataConstant(name, value, DONT_ENUM);
        } else {
            let mut pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_LocalFactory::NewAccessorPair(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
            );
            d = Descriptor::AccessorConstant(name, DirectHandle_Object::new_AccessorPair(pair), DONT_ENUM);
        }
        DescriptorArray::Append(descriptor_array_template.op_arrow().op_arrow().op_arrow(), &raw mut d);
    } else {
        let sorted_index: i32 =
            DescriptorArray::GetDetails(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry).pointer();
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            let mut d = Descriptor::DataConstant(name, value, DONT_ENUM);
            Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
            DescriptorArray::Set(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry, &raw mut d);
        } else {
            let raw_accessor =
                DescriptorArray::GetStrongValue(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry);
            let mut pair = Tagged_AccessorPair::new();
            if IsAccessorPair(raw_accessor) {
                pair = Cast_AccessorPair_Object_Tagged(raw_accessor, SourceLocation::CurrentIfDebug());
            } else {
                let new_pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_LocalFactory::NewAccessorPair(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
                let mut d =
                    Descriptor::AccessorConstant(name, DirectHandle_Object::new_AccessorPair(new_pair), DONT_ENUM);
                Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
                DescriptorArray::Set(descriptor_array_template.op_arrow().op_arrow().op_arrow(), entry, &raw mut d);
                pair = new_pair.op_deref();
            }
            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                pair,
                value_kind,
                Cast_Smi_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                kReleaseStore,
            );
        }
    }
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_NameDictionary(
    isolate: *mut Isolate,
    dictionary: Handle_NameDictionary,
    name: DirectHandle_Name,
    value: DirectHandle_Object,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle_NameDictionary {
    BaseNameDictionary_NameDictionary_b017::AddNoUpdateNextEnumerationIndex_Isolate_Handle(
        isolate, dictionary, name, value, details, entry_out,
    )
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate_Handle_NameDictionary(
    isolate: *mut LocalIsolate,
    dictionary: Handle_NameDictionary,
    name: DirectHandle_Name,
    value: DirectHandle_Object,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle_NameDictionary {
    BaseNameDictionary_NameDictionary_b017::AddNoUpdateNextEnumerationIndex_LocalIsolate_Handle(
        isolate, dictionary, name, value, details, entry_out,
    )
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_SwissNameDictionary(
    isolate: *mut Isolate,
    dictionary: Handle_SwissNameDictionary,
    name: DirectHandle_Name,
    value: DirectHandle_Object,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle_SwissNameDictionary {
    // SwissNameDictionary does not maintain the enumeration order in property
    // details, so it's a normal Add().
    SwissNameDictionary::Add_Isolate_Handle(
        isolate,
        dictionary,
        name,
        value,
        details,
        std::ptr::null_mut::<InternalIndex>(),
    )
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_Isolate(
    isolate: *mut Isolate,
    dictionary: Handle_NumberDictionary,
    element: u32,
    value: DirectHandle_Object,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> DirectHandle_NumberDictionary {
    // NumberDictionary does not maintain the enumeration order, so it's
    // a normal Add().
    DirectHandle_NumberDictionary::new_NumberDictionary(Dictionary_NumberDictionary_34b2::Add_Isolate_Handle(
        isolate, dictionary, element, value, details, entry_out,
    ))
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate(
    isolate: *mut LocalIsolate,
    dictionary: Handle_NumberDictionary,
    element: u32,
    value: DirectHandle_Object,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> DirectHandle_NumberDictionary {
    // NumberDictionary does not maintain the enumeration order, so it's
    // a normal Add().
    DirectHandle_NumberDictionary::new_NumberDictionary(Dictionary_NumberDictionary_34b2::Add_LocalIsolate_Handle(
        isolate, dictionary, element, value, details, entry_out,
    ))
}

pub unsafe fn DictionaryUpdateMaxNumberKey(dictionary: DirectHandle_NumberDictionary, element: u32) {
    NumberDictionary::UpdateMaxNumberKey(
        dictionary.op_arrow().op_arrow().op_arrow(),
        element,
        DirectHandle_JSObject::new(),
    );
    NumberDictionary::set_requires_slow_elements(dictionary.op_arrow().op_arrow().op_arrow());
}

#[inline]
pub unsafe fn ComputeEnumerationIndex(value_index: i32) -> i32 {
    // We "shift" value indices to ensure that the enumeration index for the value
    // will not overlap with minimum properties set for both class and prototype
    // objects.
    value_index.wrapping_add(
        ClassBoilerplate::kMinimumClassPropertiesCount.max(ClassBoilerplate::kMinimumPrototypePropertiesCount),
    )
}

pub const kAccessorNotDefined: i32 = -1;

#[inline]
pub unsafe fn GetExistingValueIndex(value: Tagged_Object) -> i32 {
    if IsSmi_Tagged_Object(value) { Smi::ToInt(value) } else { kAccessorNotDefined }
}

pub unsafe fn AddToDictionaryTemplate_Isolate_cf98(
    isolate: *mut Isolate,
    dictionary: Handle_NameDictionary,
    key: Handle_Name,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
        &raw mut (*dictionary.op_arrow().op_arrow()).base.base.base,
        isolate,
        DirectHandle_Name::new_Name(key),
    );
    let is_elements_dictionary: bool = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut value_handle = DirectHandle_Object::new();
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind as i32 != ClassBoilerplate::kData as i32 {
                property_kind::kAccessor
            } else {
                property_kind::kData
            },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            value_handle = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(value, isolate));
        } else {
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            value_handle = DirectHandle_Object::new_AccessorPair(pair);
        }
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle_NameDictionary::new_NameDictionary(
            DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_NameDictionary(
                isolate,
                dictionary,
                DirectHandle_Name::new_Name(key),
                value_handle,
                details,
                &raw mut entry,
            ),
        );
        let _cmp = CmpEQImpl_0648(dict.op_deref(), dictionary.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dictionary.op_arrow().op_arrow()).base.base, entry)
                .dictionary_index()
        };
        let enum_order_computed: i32 =
            if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType || is_elements_dictionary {
                kDummyEnumerationIndex
            } else {
                ComputeEnumerationIndex(key_index)
            };
        let existing_value =
            Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow().op_arrow()).base.base, entry);
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
                let existing_getter_index = GetExistingValueIndex(AccessorPair::getter(current_pair.op_arrow()));
                let existing_setter_index = GetExistingValueIndex(AccessorPair::setter(current_pair.op_arrow()));
                // At least one of the accessors must already be defined.
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to kData.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                    Dictionary_NameDictionary_67b6::ValueAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        Tagged_Object::new_TaggedImpl_1_usize(value.base),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_getter_index != kAccessorNotDefined && existing_getter_index < key_index {
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                                .op_deref()
                                .base
                                .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != kAccessorNotDefined && existing_setter_index < key_index {
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                                .op_deref()
                                .base
                                .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = Dictionary_NameDictionary_67b6::DetailsAt(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                    );
                    details = details.set_index(enum_order_computed);
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite existing value because it was defined before the computed
                // one (AccessorInfo "length" and "name" properties are always defined
                // before).
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary_NameDictionary_67b6::DetailsAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                    entry,
                    details,
                );
                Dictionary_NameDictionary_67b6::ValueAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed value appears before the existing one. Set the
                // existing entry's enum index to that of the computed one.
                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                }
            }
        } else if IsAccessorPair(existing_value) {
            // Update respective component of existing AccessorPair.
            let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
            let mut updated: bool = false;
            match value_kind {
                ClassBoilerplate::kAutoAccessor => {
                    let existing_get_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                    let existing_set_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                    if existing_get_component_index < key_index && existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    } else if existing_get_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kGetter,
                            value,
                            kReleaseStore,
                        );
                        updated = true;
                    } else if existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kSetter,
                            Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1)),
                            kReleaseStore,
                        );
                        updated = true;
                    }
                }
                ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                    let component: AccessorComponent = if value_kind as i32 == ClassBoilerplate::kGetter as i32 {
                        ACCESSOR_GETTER
                    } else {
                        ACCESSOR_SETTER
                    };
                    let existing_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                    if existing_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if !updated {
                if !is_elements_dictionary {
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kAccessor,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                }
            }
        } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
            // Overwrite the existing data property because it was defined before
            // the computed accessor property.
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(pair.op_deref(), value_kind, value);
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kAccessor,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_existing,
            );
            Dictionary_NameDictionary_67b6::DetailsAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                entry,
                details,
            );
            Dictionary_NameDictionary_67b6::ValueAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        } else if !is_elements_dictionary {
            // The enum index is unused by elements dictionaries,
            // which is why we don't need to update the property details if
            // |is_elements_dictionary| holds.
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_computed,
            );
            Dictionary_NameDictionary_67b6::DetailsAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                entry,
                details,
            );
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_Isolate_NumberDictionary_u32(
    isolate: *mut Isolate,
    dictionary: Handle_NumberDictionary,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable_NumberDictionary_b611::FindEntry_Isolate(
        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
        isolate,
        key,
    );
    let is_elements_dictionary: bool = true;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if Dictionary_NumberDictionary_34b2::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut value_handle = DirectHandle_Object::new();
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind as i32 != ClassBoilerplate::kData as i32 {
                property_kind::kAccessor
            } else {
                property_kind::kData
            },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            value_handle = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(value, isolate));
        } else {
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            value_handle = DirectHandle_Object::new_AccessorPair(pair);
        }
        // Add value to the dictionary without updating next enumeration index.
        let dict = DictionaryAddNoUpdateNextEnumerationIndex_Isolate(
            isolate,
            dictionary,
            key,
            value_handle,
            details,
            &raw mut entry,
        );
        let _cmp = CmpEQImpl_617b(dict.op_deref(), dictionary.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
        DictionaryUpdateMaxNumberKey(DirectHandle_NumberDictionary::new_NumberDictionary(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if Dictionary_NumberDictionary_34b2::kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary_NumberDictionary_34b2::DetailsAt(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 =
            if Dictionary_NumberDictionary_34b2::kIsOrderedDictionaryType || is_elements_dictionary {
                kDummyEnumerationIndex
            } else {
                ComputeEnumerationIndex(key_index)
            };
        let existing_value = Dictionary_NumberDictionary_34b2::ValueAt(
            dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
            entry,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
                let existing_getter_index = GetExistingValueIndex(AccessorPair::getter(current_pair.op_arrow()));
                let existing_setter_index = GetExistingValueIndex(AccessorPair::setter(current_pair.op_arrow()));
                // At least one of the accessors must already be defined.
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to kData.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                    Dictionary_NumberDictionary_34b2::ValueAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        Tagged_Object::new_TaggedImpl_1_usize(value.base),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_getter_index != kAccessorNotDefined && existing_getter_index < key_index {
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                                .op_deref()
                                .base
                                .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != kAccessorNotDefined && existing_setter_index < key_index {
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                                .op_deref()
                                .base
                                .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = Dictionary_NumberDictionary_34b2::DetailsAt(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                    );
                    details = details.set_index(enum_order_computed);
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite existing value because it was defined before the computed
                // one (AccessorInfo "length" and "name" properties are always defined
                // before).
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary_NumberDictionary_34b2::DetailsAtPut(
                    dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    entry,
                    details,
                );
                Dictionary_NumberDictionary_34b2::ValueAtPut(
                    dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed value appears before the existing one. Set the
                // existing entry's enum index to that of the computed one.
                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                }
            }
        } else if IsAccessorPair(existing_value) {
            // Update respective component of existing AccessorPair.
            let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
            let mut updated: bool = false;
            match value_kind {
                ClassBoilerplate::kAutoAccessor => {
                    let existing_get_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                    let existing_set_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                    if existing_get_component_index < key_index && existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    } else if existing_get_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kGetter,
                            value,
                            kReleaseStore,
                        );
                        updated = true;
                    } else if existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kSetter,
                            Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1)),
                            kReleaseStore,
                        );
                        updated = true;
                    }
                }
                ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                    let component: AccessorComponent = if value_kind as i32 == ClassBoilerplate::kGetter as i32 {
                        ACCESSOR_GETTER
                    } else {
                        ACCESSOR_SETTER
                    };
                    let existing_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                    if existing_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if !updated {
                if !is_elements_dictionary {
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kAccessor,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                }
            }
        } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
            // Overwrite the existing data property because it was defined before
            // the computed accessor property.
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(pair.op_deref(), value_kind, value);
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kAccessor,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_existing,
            );
            Dictionary_NumberDictionary_34b2::DetailsAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
                details,
            );
            Dictionary_NumberDictionary_34b2::ValueAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        } else if !is_elements_dictionary {
            // The enum index is unused by elements dictionaries,
            // which is why we don't need to update the property details if
            // |is_elements_dictionary| holds.
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_computed,
            );
            Dictionary_NumberDictionary_34b2::DetailsAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
                details,
            );
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_Isolate_7f62(
    isolate: *mut Isolate,
    dictionary: Handle_SwissNameDictionary,
    key: Handle_Name,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = SwissNameDictionary::FindEntry_Isolate_DirectHandle_Object(
        dictionary.op_arrow().op_arrow(),
        isolate,
        DirectHandle_Object::new_Name(key),
    );
    let is_elements_dictionary: bool = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if SwissNameDictionary::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut value_handle = DirectHandle_Object::new();
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind as i32 != ClassBoilerplate::kData as i32 {
                property_kind::kAccessor
            } else {
                property_kind::kData
            },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            value_handle = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(value, isolate));
        } else {
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            value_handle = DirectHandle_Object::new_AccessorPair(pair);
        }
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
            DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_SwissNameDictionary(
                isolate,
                dictionary,
                DirectHandle_Name::new_Name(key),
                value_handle,
                details,
                &raw mut entry,
            ),
        );
        let _cmp = CmpEQImpl_8239(dict.op_deref(), dictionary.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if SwissNameDictionary::kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            SwissNameDictionary::DetailsAt_InternalIndex(dictionary.op_arrow().op_arrow(), entry).dictionary_index()
        };
        let enum_order_computed: i32 = if SwissNameDictionary::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let existing_value = SwissNameDictionary::ValueAt(dictionary.op_arrow().op_arrow(), entry);
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
                let existing_getter_index = GetExistingValueIndex(AccessorPair::getter(current_pair.op_arrow()));
                let existing_setter_index = GetExistingValueIndex(AccessorPair::setter(current_pair.op_arrow()));
                // At least one of the accessors must already be defined.
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to kData.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
                    SwissNameDictionary::ValueAtPut_InternalIndex(
                        dictionary.op_arrow().op_arrow(),
                        entry,
                        Tagged_Object::new_TaggedImpl_1_usize(value.base),
                    );
                } else if existing_getter_index != kAccessorNotDefined && existing_getter_index < key_index {
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                                .op_deref()
                                .base
                                .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != kAccessorNotDefined && existing_setter_index < key_index {
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                                .op_deref()
                                .base
                                .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details =
                        SwissNameDictionary::DetailsAt_InternalIndex(dictionary.op_arrow().op_arrow(), entry);
                    details = details.set_index(enum_order_computed);
                    SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite existing value because it was defined before the computed
                // one (AccessorInfo "length" and "name" properties are always defined
                // before).
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
                SwissNameDictionary::ValueAtPut_InternalIndex(
                    dictionary.op_arrow().op_arrow(),
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                );
            } else {
                // The computed value appears before the existing one. Set the
                // existing entry's enum index to that of the computed one.
                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
                }
            }
        } else if IsAccessorPair(existing_value) {
            // Update respective component of existing AccessorPair.
            let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
            let mut updated: bool = false;
            match value_kind {
                ClassBoilerplate::kAutoAccessor => {
                    let existing_get_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                    let existing_set_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                    if existing_get_component_index < key_index && existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    } else if existing_get_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kGetter,
                            value,
                            kReleaseStore,
                        );
                        updated = true;
                    } else if existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kSetter,
                            Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1)),
                            kReleaseStore,
                        );
                        updated = true;
                    }
                }
                ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                    let component: AccessorComponent = if value_kind as i32 == ClassBoilerplate::kGetter as i32 {
                        ACCESSOR_GETTER
                    } else {
                        ACCESSOR_SETTER
                    };
                    let existing_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                    if existing_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if !updated {
                if !is_elements_dictionary {
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kAccessor,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
                }
            }
        } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
            // Overwrite the existing data property because it was defined before
            // the computed accessor property.
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            SetAccessorPlaceholderIndices(pair.op_deref(), value_kind, value);
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kAccessor,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_existing,
            );
            SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
            SwissNameDictionary::ValueAtPut_InternalIndex(
                dictionary.op_arrow().op_arrow(),
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
            );
        } else if !is_elements_dictionary {
            // The enum index is unused by elements dictionaries,
            // which is why we don't need to update the property details if
            // |is_elements_dictionary| holds.
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_computed,
            );
            SwissNameDictionary::DetailsAtPut_InternalIndex(dictionary.op_arrow().op_arrow(), entry, details);
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_LocalIsolate_cf62(
    isolate: *mut LocalIsolate,
    dictionary: Handle_NameDictionary,
    key: Handle_Name,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable_NameDictionary_bcd9::FindEntry_LocalIsolate(
        &raw mut (*dictionary.op_arrow().op_arrow()).base.base.base,
        isolate,
        DirectHandle_Name::new_Name(key),
    );
    let is_elements_dictionary: bool = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut value_handle = DirectHandle_Object::new();
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind as i32 != ClassBoilerplate::kData as i32 {
                property_kind::kAccessor
            } else {
                property_kind::kData
            },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            value_handle =
                DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi_LocalIsolate_ptr(value, isolate));
        } else {
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_LocalFactory::NewAccessorPair(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            value_handle = DirectHandle_Object::new_AccessorPair(pair);
        }
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle_NameDictionary::new_NameDictionary(
            DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate_Handle_NameDictionary(
                isolate,
                dictionary,
                DirectHandle_Name::new_Name(key),
                value_handle,
                details,
                &raw mut entry,
            ),
        );
        let _cmp = CmpEQImpl_0648(dict.op_deref(), dictionary.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dictionary.op_arrow().op_arrow()).base.base, entry)
                .dictionary_index()
        };
        let enum_order_computed: i32 =
            if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType || is_elements_dictionary {
                kDummyEnumerationIndex
            } else {
                ComputeEnumerationIndex(key_index)
            };
        let existing_value =
            Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow().op_arrow()).base.base, entry);
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
                let existing_getter_index = GetExistingValueIndex(AccessorPair::getter(current_pair.op_arrow()));
                let existing_setter_index = GetExistingValueIndex(AccessorPair::setter(current_pair.op_arrow()));
                // At least one of the accessors must already be defined.
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to kData.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                    Dictionary_NameDictionary_67b6::ValueAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        Tagged_Object::new_TaggedImpl_1_usize(value.base),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_getter_index != kAccessorNotDefined && existing_getter_index < key_index {
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_LocalFactory::null_value(
                                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != kAccessorNotDefined && existing_setter_index < key_index {
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_LocalFactory::null_value(
                                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = Dictionary_NameDictionary_67b6::DetailsAt(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                    );
                    details = details.set_index(enum_order_computed);
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite existing value because it was defined before the computed
                // one (AccessorInfo "length" and "name" properties are always defined
                // before).
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary_NameDictionary_67b6::DetailsAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                    entry,
                    details,
                );
                Dictionary_NameDictionary_67b6::ValueAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed value appears before the existing one. Set the
                // existing entry's enum index to that of the computed one.
                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                }
            }
        } else if IsAccessorPair(existing_value) {
            // Update respective component of existing AccessorPair.
            let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
            let mut updated: bool = false;
            match value_kind {
                ClassBoilerplate::kAutoAccessor => {
                    let existing_get_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                    let existing_set_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                    if existing_get_component_index < key_index && existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    } else if existing_get_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kGetter,
                            value,
                            kReleaseStore,
                        );
                        updated = true;
                    } else if existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kSetter,
                            Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1)),
                            kReleaseStore,
                        );
                        updated = true;
                    }
                }
                ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                    let component: AccessorComponent = if value_kind as i32 == ClassBoilerplate::kGetter as i32 {
                        ACCESSOR_GETTER
                    } else {
                        ACCESSOR_SETTER
                    };
                    let existing_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                    if existing_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if !updated {
                if !is_elements_dictionary {
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kAccessor,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NameDictionary_67b6::DetailsAtPut(
                        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                        entry,
                        details,
                    );
                }
            }
        } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
            // Overwrite the existing data property because it was defined before
            // the computed accessor property.
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_LocalFactory::NewAccessorPair(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
            SetAccessorPlaceholderIndices(pair.op_deref(), value_kind, value);
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kAccessor,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_existing,
            );
            Dictionary_NameDictionary_67b6::DetailsAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                entry,
                details,
            );
            Dictionary_NameDictionary_67b6::ValueAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        } else if !is_elements_dictionary {
            // The enum index is unused by elements dictionaries,
            // which is why we don't need to update the property details if
            // |is_elements_dictionary| holds.
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_computed,
            );
            Dictionary_NameDictionary_67b6::DetailsAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                entry,
                details,
            );
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_LocalIsolate_2e47(
    isolate: *mut LocalIsolate,
    dictionary: Handle_NumberDictionary,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable_NumberDictionary_b611::FindEntry_LocalIsolate(
        &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
        isolate,
        key,
    );
    let is_elements_dictionary: bool = true;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if Dictionary_NumberDictionary_34b2::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut value_handle = DirectHandle_Object::new();
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind as i32 != ClassBoilerplate::kData as i32 {
                property_kind::kAccessor
            } else {
                property_kind::kData
            },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            value_handle =
                DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi_LocalIsolate_ptr(value, isolate));
        } else {
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_LocalFactory::NewAccessorPair(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
            SetAccessorPlaceholderIndices(
                pair.op_deref(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            value_handle = DirectHandle_Object::new_AccessorPair(pair);
        }
        // Add value to the dictionary without updating next enumeration index.
        let dict = DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate(
            isolate,
            dictionary,
            key,
            value_handle,
            details,
            &raw mut entry,
        );
        let _cmp = CmpEQImpl_617b(dict.op_deref(), dictionary.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
        DictionaryUpdateMaxNumberKey(DirectHandle_NumberDictionary::new_NumberDictionary(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if Dictionary_NumberDictionary_34b2::kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary_NumberDictionary_34b2::DetailsAt(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 =
            if Dictionary_NumberDictionary_34b2::kIsOrderedDictionaryType || is_elements_dictionary {
                kDummyEnumerationIndex
            } else {
                ComputeEnumerationIndex(key_index)
            };
        let existing_value = Dictionary_NumberDictionary_34b2::ValueAt(
            dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
            entry,
        );
        if value_kind as i32 == ClassBoilerplate::kData as i32 {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
                let existing_getter_index = GetExistingValueIndex(AccessorPair::getter(current_pair.op_arrow()));
                let existing_setter_index = GetExistingValueIndex(AccessorPair::setter(current_pair.op_arrow()));
                // At least one of the accessors must already be defined.
                if existing_getter_index < key_index && existing_setter_index < key_index {
                    // Either both getter and setter were defined before the computed
                    // method or just one of them was defined before while the other one
                    // was not defined yet, so overwrite property to kData.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                    Dictionary_NumberDictionary_34b2::ValueAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        Tagged_Object::new_TaggedImpl_1_usize(value.base),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_getter_index != kAccessorNotDefined && existing_getter_index < key_index {
                    // Getter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the setter method. So we clear
                    // the getter.
                    AccessorPair::set_getter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_LocalFactory::null_value(
                                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if existing_setter_index != kAccessorNotDefined && existing_setter_index < key_index {
                    // Setter was defined and it was done before the computed method
                    // and then it was overwritten by the current computed method which
                    // in turn was later overwritten by the getter method. So we clear
                    // the setter.
                    AccessorPair::set_setter(
                        current_pair.op_arrow(),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_LocalFactory::null_value(
                                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = Dictionary_NumberDictionary_34b2::DetailsAt(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                    );
                    details = details.set_index(enum_order_computed);
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite existing value because it was defined before the computed
                // one (AccessorInfo "length" and "name" properties are always defined
                // before).
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary_NumberDictionary_34b2::DetailsAtPut(
                    dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    entry,
                    details,
                );
                Dictionary_NumberDictionary_34b2::ValueAtPut(
                    dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(value.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed value appears before the existing one. Set the
                // existing entry's enum index to that of the computed one.
                if !is_elements_dictionary {
                    // The enum index is unused by elements dictionaries,
                    // which is why we don't need to update the property details if
                    // |is_elements_dictionary| holds.
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                }
            }
        } else if IsAccessorPair(existing_value) {
            // Update respective component of existing AccessorPair.
            let current_pair = Cast_AccessorPair_Object_Tagged(existing_value, SourceLocation::CurrentIfDebug());
            let mut updated: bool = false;
            match value_kind {
                ClassBoilerplate::kAutoAccessor => {
                    let existing_get_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                    let existing_set_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                    if existing_get_component_index < key_index && existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    } else if existing_get_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kGetter,
                            value,
                            kReleaseStore,
                        );
                        updated = true;
                    } else if existing_set_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(
                            current_pair,
                            ClassBoilerplate::kSetter,
                            Smi::FromInt(Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1)),
                            kReleaseStore,
                        );
                        updated = true;
                    }
                }
                ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                    let component: AccessorComponent = if value_kind as i32 == ClassBoilerplate::kGetter as i32 {
                        ACCESSOR_GETTER
                    } else {
                        ACCESSOR_SETTER
                    };
                    let existing_component_index =
                        GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                    if existing_component_index < key_index {
                        SetAccessorPlaceholderIndices_ReleaseStoreTag(current_pair, value_kind, value, kReleaseStore);
                        updated = true;
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if !updated {
                if !is_elements_dictionary {
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kAccessor,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_computed,
                    );
                    Dictionary_NumberDictionary_34b2::DetailsAtPut(
                        dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                        entry,
                        details,
                    );
                }
            }
        } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
            // Overwrite the existing data property because it was defined before
            // the computed accessor property.
            let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_LocalFactory::NewAccessorPair(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
            SetAccessorPlaceholderIndices(pair.op_deref(), value_kind, value);
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kAccessor,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_existing,
            );
            Dictionary_NumberDictionary_34b2::DetailsAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
                details,
            );
            Dictionary_NumberDictionary_34b2::ValueAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        } else if !is_elements_dictionary {
            // The enum index is unused by elements dictionaries,
            // which is why we don't need to update the property details if
            // |is_elements_dictionary| holds.
            let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                DONT_ENUM,
                PropertyDetails::kConstIfDictConstnessTracking,
                enum_order_computed,
            );
            Dictionary_NumberDictionary_34b2::DetailsAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                entry,
                details,
            );
        }
    }
}

// Helper class that eases building of a properties, elements and computed
// properties templates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDescriptor_Isolate {
    pub property_slack_: i32,
    pub property_count_: i32,
    pub next_enumeration_index_: i32,
    pub element_count_: i32,
    pub computed_count_: i32,
    pub current_computed_index_: u32,
    pub descriptor_array_template_: Handle_DescriptorArray,
    // Is either a NameDictionary or SwissNameDictionary.
    pub properties_dictionary_template_: Handle_HeapObject,
    pub elements_dictionary_template_: Handle_NumberDictionary,
    pub computed_properties_: Handle_FixedArray,
    // This temporary handle is used for storing to descriptor array.
    pub temp_handle_: Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDescriptor_LocalIsolate {
    pub property_slack_: i32,
    pub property_count_: i32,
    pub next_enumeration_index_: i32,
    pub element_count_: i32,
    pub computed_count_: i32,
    pub current_computed_index_: u32,
    pub descriptor_array_template_: Handle_DescriptorArray,
    // Is either a NameDictionary or SwissNameDictionary.
    pub properties_dictionary_template_: Handle_HeapObject,
    pub elements_dictionary_template_: Handle_NumberDictionary,
    pub computed_properties_: Handle_FixedArray,
    // This temporary handle is used for storing to descriptor array.
    pub temp_handle_: Handle_Object,
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn IncComputedCount(this: *mut Self) {
        (*this).computed_count_ = (*this).computed_count_.wrapping_add(1);
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn IncComputedCount(this: *mut Self) {
        (*this).computed_count_ = (*this).computed_count_.wrapping_add(1);
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn IncPropertiesCount(this: *mut Self) {
        (*this).property_count_ = (*this).property_count_.wrapping_add(1);
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn IncPropertiesCount(this: *mut Self) {
        (*this).property_count_ = (*this).property_count_.wrapping_add(1);
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn IncElementsCount(this: *mut Self) { (*this).element_count_ = (*this).element_count_.wrapping_add(1); }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn IncElementsCount(this: *mut Self) { (*this).element_count_ = (*this).element_count_.wrapping_add(1); }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn new(property_slack: i32) -> Self {
        Self {
            property_slack_: property_slack,
            property_count_: 0,
            next_enumeration_index_: PropertyDetails::kInitialIndex,
            element_count_: 0,
            computed_count_: 0,
            current_computed_index_: 0,
            descriptor_array_template_: Handle_DescriptorArray::new(),
            properties_dictionary_template_: Handle_HeapObject::new(),
            elements_dictionary_template_: Handle_NumberDictionary::new(),
            computed_properties_: Handle_FixedArray::new(),
            temp_handle_: Handle_Object::new(),
        }
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn new(property_slack: i32) -> Self {
        Self {
            property_slack_: property_slack,
            property_count_: 0,
            next_enumeration_index_: PropertyDetails::kInitialIndex,
            element_count_: 0,
            computed_count_: 0,
            current_computed_index_: 0,
            descriptor_array_template_: Handle_DescriptorArray::new(),
            properties_dictionary_template_: Handle_HeapObject::new(),
            elements_dictionary_template_: Handle_NumberDictionary::new(),
            computed_properties_: Handle_FixedArray::new(),
            temp_handle_: Handle_Object::new(),
        }
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn HasDictionaryProperties(this: *const Self) -> bool {
        (*this).computed_count_ > 0
            || (*this).property_count_.wrapping_add((*this).property_slack_) > kMaxNumberOfDescriptors
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn HasDictionaryProperties(this: *const Self) -> bool {
        (*this).computed_count_ > 0
            || (*this).property_count_.wrapping_add((*this).property_slack_) > kMaxNumberOfDescriptors
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn properties_template(this: *const Self) -> Handle_Object {
        if Self::HasDictionaryProperties(this) {
            Handle_Object::new_HeapObject((*this).properties_dictionary_template_)
        } else {
            Cast_Object_DescriptorArray_Handle((*this).descriptor_array_template_, SourceLocation::CurrentIfDebug())
        }
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn properties_template(this: *const Self) -> Handle_Object {
        if Self::HasDictionaryProperties(this) {
            Handle_Object::new_HeapObject((*this).properties_dictionary_template_)
        } else {
            Cast_Object_DescriptorArray_Handle((*this).descriptor_array_template_, SourceLocation::CurrentIfDebug())
        }
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn elements_template(this: *const Self) -> Handle_NumberDictionary {
        (*this).elements_dictionary_template_
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn elements_template(this: *const Self) -> Handle_NumberDictionary {
        (*this).elements_dictionary_template_
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn computed_properties(this: *const Self) -> Handle_FixedArray { (*this).computed_properties_ }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn computed_properties(this: *const Self) -> Handle_FixedArray { (*this).computed_properties_ }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn CreateTemplates(this: *mut Self, isolate: *mut Isolate) {
        let factory = Isolate::factory(isolate);
        (*this).descriptor_array_template_ =
            FactoryBase_Factory::empty_descriptor_array(factory as *mut FactoryBase_Factory);
        (*this).properties_dictionary_template_ = Handle_HeapObject::new_NameDictionary(
            FactoryBase_Factory::empty_property_dictionary(factory as *mut FactoryBase_Factory),
        );
        if (*this).property_count_ != 0 || (*this).computed_count_ != 0 || (*this).property_slack_ != 0 {
            if Self::HasDictionaryProperties(this) {
                let need_space_for: i32 =
                    (*this).property_count_.wrapping_add((*this).computed_count_).wrapping_add((*this).property_slack_);
                (*this).properties_dictionary_template_ =
                    Handle_HeapObject::new_NameDictionary(NameDictionary::New_Isolate(
                        isolate,
                        need_space_for,
                        allocation_type::kOld,
                        USE_DEFAULT_MINIMUM_CAPACITY,
                    ));
            } else {
                (*this).descriptor_array_template_ = DescriptorArray::Allocate_Isolate(
                    isolate,
                    0,
                    (*this).property_count_.wrapping_add((*this).property_slack_),
                    allocation_type::kOld,
                );
            }
        }
        (*this).elements_dictionary_template_ = if (*this).element_count_ != 0 || (*this).computed_count_ != 0 {
            HashTable_NumberDictionary_b611::New_Isolate(
                isolate,
                (*this).element_count_.wrapping_add((*this).computed_count_) as u32,
                allocation_type::kOld,
                USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            FactoryBase_Factory::empty_slow_element_dictionary(factory as *mut FactoryBase_Factory)
        };
        (*this).computed_properties_ = if (*this).computed_count_ != 0 {
            FactoryBase_Factory::NewFixedArray(
                factory as *mut FactoryBase_Factory,
                (*this).computed_count_ as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
        } else {
            FactoryBase_Factory::empty_fixed_array(factory as *mut FactoryBase_Factory)
        };
        (*this).temp_handle_ = Handle_Object::new_Smi(handle_Smi(Smi::zero(), isolate));
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn CreateTemplates(this: *mut Self, isolate: *mut LocalIsolate) {
        let factory = LocalIsolate::factory(isolate);
        (*this).descriptor_array_template_ =
            FactoryBase_LocalFactory::empty_descriptor_array(factory as *mut FactoryBase_LocalFactory);
        (*this).properties_dictionary_template_ = Handle_HeapObject::new_NameDictionary(
            FactoryBase_LocalFactory::empty_property_dictionary(factory as *mut FactoryBase_LocalFactory),
        );
        if (*this).property_count_ != 0 || (*this).computed_count_ != 0 || (*this).property_slack_ != 0 {
            if Self::HasDictionaryProperties(this) {
                let need_space_for: i32 =
                    (*this).property_count_.wrapping_add((*this).computed_count_).wrapping_add((*this).property_slack_);
                (*this).properties_dictionary_template_ =
                    Handle_HeapObject::new_NameDictionary(NameDictionary::New_LocalIsolate(
                        isolate,
                        need_space_for,
                        allocation_type::kOld,
                        USE_DEFAULT_MINIMUM_CAPACITY,
                    ));
            } else {
                (*this).descriptor_array_template_ = DescriptorArray::Allocate_LocalIsolate(
                    isolate,
                    0,
                    (*this).property_count_.wrapping_add((*this).property_slack_),
                    allocation_type::kOld,
                );
            }
        }
        (*this).elements_dictionary_template_ = if (*this).element_count_ != 0 || (*this).computed_count_ != 0 {
            HashTable_NumberDictionary_b611::New_LocalIsolate(
                isolate,
                (*this).element_count_.wrapping_add((*this).computed_count_) as u32,
                allocation_type::kOld,
                USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            FactoryBase_LocalFactory::empty_slow_element_dictionary(factory as *mut FactoryBase_LocalFactory)
        };
        (*this).computed_properties_ = if (*this).computed_count_ != 0 {
            FactoryBase_LocalFactory::NewFixedArray(
                factory as *mut FactoryBase_LocalFactory,
                (*this).computed_count_ as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
        } else {
            FactoryBase_LocalFactory::empty_fixed_array(factory as *mut FactoryBase_LocalFactory)
        };
        (*this).temp_handle_ = Handle_Object::new_Smi(handle_Smi_LocalIsolate_ptr(Smi::zero(), isolate));
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn AddConstant(
        this: *mut Self,
        isolate: *mut Isolate,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
        attribs: PropertyAttributes,
    ) {
        let is_accessor = IsAccessorInfo(value.op_deref());
        if Self::HasDictionaryProperties(this) {
            let kind: PropertyKind = if is_accessor { property_kind::kAccessor } else { property_kind::kData };
            let enum_order: i32 = (*this).next_enumeration_index_;
            (*this).next_enumeration_index_ = enum_order.wrapping_add(1);
            let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                kind,
                attribs,
                property_cell_type::kNoCell,
                enum_order,
            );
            (*this).properties_dictionary_template_ = Handle_HeapObject::new_NameDictionary(
                DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_NameDictionary(
                    isolate,
                    Self::properties_dictionary_template(this),
                    name,
                    value,
                    details,
                    std::ptr::null_mut::<InternalIndex>(),
                ),
            );
        } else {
            let mut d: Descriptor = if is_accessor {
                Descriptor::AccessorConstant(name, value, attribs)
            } else {
                Descriptor::DataConstant(name, value, attribs)
            };
            DescriptorArray::Append((*this).descriptor_array_template_.op_arrow().op_arrow(), &raw mut d);
        }
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn AddConstant(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
        attribs: PropertyAttributes,
    ) {
        let is_accessor = IsAccessorInfo(value.op_deref());
        if Self::HasDictionaryProperties(this) {
            let kind: PropertyKind = if is_accessor { property_kind::kAccessor } else { property_kind::kData };
            let enum_order: i32 = (*this).next_enumeration_index_;
            (*this).next_enumeration_index_ = enum_order.wrapping_add(1);
            let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                kind,
                attribs,
                property_cell_type::kNoCell,
                enum_order,
            );
            (*this).properties_dictionary_template_ = Handle_HeapObject::new_NameDictionary(
                DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate_Handle_NameDictionary(
                    isolate,
                    Self::properties_dictionary_template(this),
                    name,
                    value,
                    details,
                    std::ptr::null_mut::<InternalIndex>(),
                ),
            );
        } else {
            let mut d: Descriptor = if is_accessor {
                Descriptor::AccessorConstant(name, value, attribs)
            } else {
                Descriptor::DataConstant(name, value, attribs)
            };
            DescriptorArray::Append((*this).descriptor_array_template_.op_arrow().op_arrow(), &raw mut d);
        }
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn AddNamedProperty(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Handle_Name,
        value_kind: ClassBoilerplate_ValueKind,
        value_index: i32,
    ) {
        let value = Smi::FromInt(value_index);
        if Self::HasDictionaryProperties(this) {
            Self::UpdateNextEnumerationIndex(this, value_index);
            AddToDictionaryTemplate_Isolate_cf98(
                isolate,
                Self::properties_dictionary_template(this),
                name,
                value_index,
                value_kind,
                value,
            );
        } else {
            Handle_Object::PatchValue(&raw mut (*this).temp_handle_, Tagged_Object::new_TaggedImpl_1_usize(value.base));
            AddToDescriptorArrayTemplate_Isolate(
                isolate,
                DirectHandle_DescriptorArray::new_DescriptorArray((*this).descriptor_array_template_),
                DirectHandle_Name::new_Name(name),
                value_kind,
                DirectHandle_Object::new_Object((*this).temp_handle_),
            );
        }
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn AddNamedProperty(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        name: Handle_Name,
        value_kind: ClassBoilerplate_ValueKind,
        value_index: i32,
    ) {
        let value = Smi::FromInt(value_index);
        if Self::HasDictionaryProperties(this) {
            Self::UpdateNextEnumerationIndex(this, value_index);
            AddToDictionaryTemplate_LocalIsolate_cf62(
                isolate,
                Self::properties_dictionary_template(this),
                name,
                value_index,
                value_kind,
                value,
            );
        } else {
            Handle_Object::PatchValue(&raw mut (*this).temp_handle_, Tagged_Object::new_TaggedImpl_1_usize(value.base));
            AddToDescriptorArrayTemplate_LocalIsolate(
                isolate,
                DirectHandle_DescriptorArray::new_DescriptorArray((*this).descriptor_array_template_),
                DirectHandle_Name::new_Name(name),
                value_kind,
                DirectHandle_Object::new_Object((*this).temp_handle_),
            );
        }
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn AddIndexedProperty(
        this: *mut Self,
        isolate: *mut Isolate,
        element: u32,
        value_kind: ClassBoilerplate_ValueKind,
        value_index: i32,
    ) {
        let value = Smi::FromInt(value_index);
        AddToDictionaryTemplate_Isolate_NumberDictionary_u32(
            isolate,
            (*this).elements_dictionary_template_,
            element,
            value_index,
            value_kind,
            value,
        );
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn AddIndexedProperty(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        element: u32,
        value_kind: ClassBoilerplate_ValueKind,
        value_index: i32,
    ) {
        let value = Smi::FromInt(value_index);
        AddToDictionaryTemplate_LocalIsolate_2e47(
            isolate,
            (*this).elements_dictionary_template_,
            element,
            value_index,
            value_kind,
            value,
        );
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn AddComputed(this: *mut Self, value_kind: ClassBoilerplate_ValueKind, key_index: i32) {
        let value_index: i32 = key_index.wrapping_add(1);
        Self::UpdateNextEnumerationIndex(this, value_index);
        let flags = EncodeComputedEntry(value_kind, key_index as u32);
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            (*this).computed_properties_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            {
                let v_1 = (*this).current_computed_index_;
                (*this).current_computed_index_ = v_1.wrapping_add(1);
                v_1
            },
            Smi::FromInt(flags),
        );
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn AddComputed(this: *mut Self, value_kind: ClassBoilerplate_ValueKind, key_index: i32) {
        let value_index: i32 = key_index.wrapping_add(1);
        Self::UpdateNextEnumerationIndex(this, value_index);
        let flags = EncodeComputedEntry(value_kind, key_index as u32);
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            (*this).computed_properties_.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            {
                let v_1 = (*this).current_computed_index_;
                (*this).current_computed_index_ = v_1.wrapping_add(1);
                v_1
            },
            Smi::FromInt(flags),
        );
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn UpdateNextEnumerationIndex(this: *mut Self, value_index: i32) {
        let current_index = ComputeEnumerationIndex(value_index);
        (*this).next_enumeration_index_ = current_index.wrapping_add(1);
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn UpdateNextEnumerationIndex(this: *mut Self, value_index: i32) {
        let current_index = ComputeEnumerationIndex(value_index);
        (*this).next_enumeration_index_ = current_index.wrapping_add(1);
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn Finalize(this: *mut Self, isolate: *mut Isolate) {
        if Self::HasDictionaryProperties(this) {
            BaseNameDictionary_NameDictionary_b017::set_next_enumeration_index(
                Self::properties_dictionary_template(this).op_arrow().op_arrow()
                    as *mut BaseNameDictionary_NameDictionary_b017,
                (*this).next_enumeration_index_,
            );
        }
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn Finalize(this: *mut Self, isolate: *mut LocalIsolate) {
        if Self::HasDictionaryProperties(this) {
            BaseNameDictionary_NameDictionary_b017::set_next_enumeration_index(
                Self::properties_dictionary_template(this).op_arrow().op_arrow()
                    as *mut BaseNameDictionary_NameDictionary_b017,
                (*this).next_enumeration_index_,
            );
        }
    }
}

impl ObjectDescriptor_Isolate {
    #[inline]
    pub unsafe fn properties_dictionary_template(this: *const Self) -> Handle_NameDictionary {
        Cast_NameDictionary_HeapObject_Handle((*this).properties_dictionary_template_, SourceLocation::CurrentIfDebug())
    }
}

impl ObjectDescriptor_LocalIsolate {
    #[inline]
    pub unsafe fn properties_dictionary_template(this: *const Self) -> Handle_NameDictionary {
        Cast_NameDictionary_HeapObject_Handle((*this).properties_dictionary_template_, SourceLocation::CurrentIfDebug())
    }
}

impl ClassBoilerplate {
    pub unsafe fn AddToPropertiesTemplate_Isolate_NameDictionary(
        isolate: *mut Isolate,
        dictionary: Handle_NameDictionary,
        name: Handle_Name,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_Isolate_cf98(isolate, dictionary, name, key_index, value_kind, value);
    }

    pub unsafe fn AddToPropertiesTemplate_Isolate_SwissNameDictionary(
        isolate: *mut Isolate,
        dictionary: Handle_SwissNameDictionary,
        name: Handle_Name,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_Isolate_7f62(isolate, dictionary, name, key_index, value_kind, value);
    }

    pub unsafe fn AddToPropertiesTemplate_LocalIsolate_NameDictionary(
        isolate: *mut LocalIsolate,
        dictionary: Handle_NameDictionary,
        name: Handle_Name,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_LocalIsolate_cf62(isolate, dictionary, name, key_index, value_kind, value);
    }

    pub unsafe fn AddToElementsTemplate_Isolate(
        isolate: *mut Isolate,
        dictionary: Handle_NumberDictionary,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_Isolate_NumberDictionary_u32(isolate, dictionary, key, key_index, value_kind, value);
    }

    pub unsafe fn AddToElementsTemplate_LocalIsolate(
        isolate: *mut LocalIsolate,
        dictionary: Handle_NumberDictionary,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_LocalIsolate_2e47(isolate, dictionary, key, key_index, value_kind, value);
    }

    // static
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        expr: *mut ClassLiteral,
        allocation: AllocationType,
    ) -> Handle_ClassBoilerplate {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        let mut scope = HandleScope::new(isolate);
        let _scope = rt::guard(&raw mut scope);
        let factory = Isolate::factory(isolate);
        let mut static_desc = ObjectDescriptor_Isolate::new(Self::kMinimumClassPropertiesCount);
        let mut instance_desc = ObjectDescriptor_Isolate::new(Self::kMinimumPrototypePropertiesCount);
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(ClassLiteral::public_members(expr)) {
            let property = *ZoneList_ClassLiteralProperty_ptr::at(ClassLiteral::public_members(expr), i);
            let desc: *mut ObjectDescriptor_Isolate =
                if ClassLiteralProperty::is_static(property) { &raw mut static_desc } else { &raw mut instance_desc };
            if (*property).base.is_computed_name() {
                if ClassLiteralProperty::kind(property) != ClassLiteralProperty::FIELD {
                    ObjectDescriptor_Isolate::IncComputedCount(desc);
                }
            } else if Literal::IsPropertyName(AstNode::AsLiteral((*property).base.key() as *mut AstNode)) {
                ObjectDescriptor_Isolate::IncPropertiesCount(desc);
            } else {
                ObjectDescriptor_Isolate::IncElementsCount(desc);
            }
            i = i.wrapping_add(1);
        }
        //
        // Initialize class object template.
        //
        ObjectDescriptor_Isolate::CreateTemplates(&raw mut static_desc, isolate);
        // Add length_accessor.
        let attribs = (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes;
        ObjectDescriptor_Isolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_AccessorInfo(Factory::function_length_accessor(factory)),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes;
        ObjectDescriptor_Isolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_AccessorInfo(Factory::function_name_accessor(factory)),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = (DONT_ENUM as i32 | DONT_DELETE as i32 | READ_ONLY as i32) as PropertyAttributes;
        ObjectDescriptor_Isolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::prototype_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_AccessorInfo(Factory::function_prototype_accessor(factory)),
            attribs,
        );
        let class_positions = DirectHandle_ClassPositions::new_ClassPositions(FactoryBase_Factory::NewClassPositions(
            factory as *mut FactoryBase_Factory,
            ClassLiteral::start_position(expr),
            ClassLiteral::end_position(expr),
        ));
        ObjectDescriptor_Isolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::class_positions_symbol(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_ClassPositions(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        ObjectDescriptor_Isolate::CreateTemplates(&raw mut instance_desc, isolate);
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::kConstructorArgumentIndex as i32).base),
            isolate,
        );
        ObjectDescriptor_Isolate::AddConstant(
            &raw mut instance_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(
                factory as *mut FactoryBase_Factory,
            )),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::kFirstDynamicArgumentIndex as i32;
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(ClassLiteral::public_members(expr)) {
            'next: {
                let property = *ZoneList_ClassLiteralProperty_ptr::at(ClassLiteral::public_members(expr), i);
                let mut value_kind: ClassBoilerplate_ValueKind = 0;
                let value_index = dynamic_argument_index;
                match ClassLiteralProperty::kind(property) {
                    ClassLiteralProperty::METHOD => {
                        value_kind = Self::kData;
                    }
                    ClassLiteralProperty::GETTER => {
                        value_kind = Self::kGetter;
                    }
                    ClassLiteralProperty::SETTER => {
                        value_kind = Self::kSetter;
                    }
                    ClassLiteralProperty::FIELD => {
                        if (*property).base.is_computed_name() {
                            dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                        }
                        break 'next;
                    }
                    ClassLiteralProperty::AUTO_ACCESSOR => {
                        value_kind = Self::kAutoAccessor;
                        // Auto-accessors have two arguments (getter and setter).
                        dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                    }
                    _ => {}
                }
                let desc: *mut ObjectDescriptor_Isolate = if ClassLiteralProperty::is_static(property) {
                    &raw mut static_desc
                } else {
                    &raw mut instance_desc
                };
                if (*property).base.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2);
                    ObjectDescriptor_Isolate::AddComputed(desc, value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let mut index: u32 = 0;
                if Literal::AsArrayIndex(key_literal, &raw mut index) {
                    ObjectDescriptor_Isolate::AddIndexedProperty(desc, isolate, index, value_kind, value_index);
                } else {
                    let name = Handle_String_::new_InternalizedString(AstRawString::string(
                        Literal::AsRawPropertyName(key_literal),
                    ));
                    ObjectDescriptor_Isolate::AddNamedProperty(
                        desc,
                        isolate,
                        Handle_Name::new_String_(name),
                        value_kind,
                        value_index,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        ObjectDescriptor_Isolate::Finalize(&raw mut static_desc, isolate);
        ObjectDescriptor_Isolate::Finalize(&raw mut instance_desc, isolate);
        let result = indirect_handle_ClassBoilerplate(
            FactoryBase_Factory::New_ClassBoilerplate_0003(
                factory as *mut FactoryBase_Factory,
                allocation,
                &raw mut dynamic_argument_index,
                &mut ObjectDescriptor_Isolate::properties_template(&raw const static_desc),
                &mut ObjectDescriptor_Isolate::elements_template(&raw const static_desc),
                &mut ObjectDescriptor_Isolate::computed_properties(&raw const static_desc),
                &mut ObjectDescriptor_Isolate::properties_template(&raw const instance_desc),
                &mut ObjectDescriptor_Isolate::elements_template(&raw const instance_desc),
                &mut ObjectDescriptor_Isolate::computed_properties(&raw const instance_desc),
            ),
            isolate,
        );
        HandleScope::CloseAndEscape_ClassBoilerplate_Handle(&raw mut scope, result)
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        expr: *mut ClassLiteral,
        allocation: AllocationType,
    ) -> Handle_ClassBoilerplate {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        let mut scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut scope, isolate);
        let _scope = rt::guard(&raw mut scope);
        let factory = LocalIsolate::factory(isolate);
        let mut static_desc = ObjectDescriptor_LocalIsolate::new(Self::kMinimumClassPropertiesCount);
        let mut instance_desc = ObjectDescriptor_LocalIsolate::new(Self::kMinimumPrototypePropertiesCount);
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(ClassLiteral::public_members(expr)) {
            let property = *ZoneList_ClassLiteralProperty_ptr::at(ClassLiteral::public_members(expr), i);
            let desc: *mut ObjectDescriptor_LocalIsolate =
                if ClassLiteralProperty::is_static(property) { &raw mut static_desc } else { &raw mut instance_desc };
            if (*property).base.is_computed_name() {
                if ClassLiteralProperty::kind(property) != ClassLiteralProperty::FIELD {
                    ObjectDescriptor_LocalIsolate::IncComputedCount(desc);
                }
            } else if Literal::IsPropertyName(AstNode::AsLiteral((*property).base.key() as *mut AstNode)) {
                ObjectDescriptor_LocalIsolate::IncPropertiesCount(desc);
            } else {
                ObjectDescriptor_LocalIsolate::IncElementsCount(desc);
            }
            i = i.wrapping_add(1);
        }
        //
        // Initialize class object template.
        //
        ObjectDescriptor_LocalIsolate::CreateTemplates(&raw mut static_desc, isolate);
        // Add length_accessor.
        let attribs = (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes;
        ObjectDescriptor_LocalIsolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_LocalFactory::length_string(
                factory as *mut FactoryBase_LocalFactory,
            )),
            DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(LocalFactory::function_length_accessor(
                factory,
            )),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes;
        ObjectDescriptor_LocalIsolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_LocalFactory::name_string(
                factory as *mut FactoryBase_LocalFactory,
            )),
            DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(LocalFactory::function_name_accessor(
                factory,
            )),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = (DONT_ENUM as i32 | DONT_DELETE as i32 | READ_ONLY as i32) as PropertyAttributes;
        ObjectDescriptor_LocalIsolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_LocalFactory::prototype_string(
                factory as *mut FactoryBase_LocalFactory,
            )),
            DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(LocalFactory::function_prototype_accessor(
                factory,
            )),
            attribs,
        );
        let class_positions =
            DirectHandle_ClassPositions::new_ClassPositions(FactoryBase_LocalFactory::NewClassPositions(
                factory as *mut FactoryBase_LocalFactory,
                ClassLiteral::start_position(expr),
                ClassLiteral::end_position(expr),
            ));
        ObjectDescriptor_LocalIsolate::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle_Name::new_Symbol(FactoryBase_LocalFactory::class_positions_symbol(
                factory as *mut FactoryBase_LocalFactory,
            )),
            DirectHandle_Object::new_ClassPositions(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        ObjectDescriptor_LocalIsolate::CreateTemplates(&raw mut instance_desc, isolate);
        let value = DirectHandle_Object::new_Tagged_Object_LocalIsolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::kConstructorArgumentIndex as i32).base),
            isolate,
        );
        ObjectDescriptor_LocalIsolate::AddConstant(
            &raw mut instance_desc,
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_LocalFactory::constructor_string(
                factory as *mut FactoryBase_LocalFactory,
            )),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::kFirstDynamicArgumentIndex as i32;
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(ClassLiteral::public_members(expr)) {
            'next: {
                let property = *ZoneList_ClassLiteralProperty_ptr::at(ClassLiteral::public_members(expr), i);
                let mut value_kind: ClassBoilerplate_ValueKind = 0;
                let value_index = dynamic_argument_index;
                match ClassLiteralProperty::kind(property) {
                    ClassLiteralProperty::METHOD => {
                        value_kind = Self::kData;
                    }
                    ClassLiteralProperty::GETTER => {
                        value_kind = Self::kGetter;
                    }
                    ClassLiteralProperty::SETTER => {
                        value_kind = Self::kSetter;
                    }
                    ClassLiteralProperty::FIELD => {
                        if (*property).base.is_computed_name() {
                            dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                        }
                        break 'next;
                    }
                    ClassLiteralProperty::AUTO_ACCESSOR => {
                        value_kind = Self::kAutoAccessor;
                        // Auto-accessors have two arguments (getter and setter).
                        dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                    }
                    _ => {}
                }
                let desc: *mut ObjectDescriptor_LocalIsolate = if ClassLiteralProperty::is_static(property) {
                    &raw mut static_desc
                } else {
                    &raw mut instance_desc
                };
                if (*property).base.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2);
                    ObjectDescriptor_LocalIsolate::AddComputed(desc, value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let mut index: u32 = 0;
                if Literal::AsArrayIndex(key_literal, &raw mut index) {
                    ObjectDescriptor_LocalIsolate::AddIndexedProperty(desc, isolate, index, value_kind, value_index);
                } else {
                    let name = Handle_String_::new_InternalizedString(AstRawString::string(
                        Literal::AsRawPropertyName(key_literal),
                    ));
                    ObjectDescriptor_LocalIsolate::AddNamedProperty(
                        desc,
                        isolate,
                        Handle_Name::new_String_(name),
                        value_kind,
                        value_index,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        ObjectDescriptor_LocalIsolate::Finalize(&raw mut static_desc, isolate);
        ObjectDescriptor_LocalIsolate::Finalize(&raw mut instance_desc, isolate);
        let result = indirect_handle_ClassBoilerplate_LocalIsolate_ptr(
            FactoryBase_LocalFactory::New_ClassBoilerplate_6d0b(
                factory as *mut FactoryBase_LocalFactory,
                allocation,
                &raw mut dynamic_argument_index,
                &mut ObjectDescriptor_LocalIsolate::properties_template(&raw const static_desc),
                &mut ObjectDescriptor_LocalIsolate::elements_template(&raw const static_desc),
                &mut ObjectDescriptor_LocalIsolate::computed_properties(&raw const static_desc),
                &mut ObjectDescriptor_LocalIsolate::properties_template(&raw const instance_desc),
                &mut ObjectDescriptor_LocalIsolate::elements_template(&raw const instance_desc),
                &mut ObjectDescriptor_LocalIsolate::computed_properties(&raw const instance_desc),
            ),
            isolate,
        );
        LocalHandleScope::CloseAndEscape_ClassBoilerplate_Handle(&raw mut scope, result)
    }
}

impl ArrayBoilerplateDescription {
    pub unsafe fn BriefPrintDetails(this: *mut Self, os: *mut ostream) {
        op_shl(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                    ElementsKindToString(Self::elements_kind(this)),
                ),
                c", ".as_ptr(),
            ),
            &Brief::new_1(Self::constant_elements(this).base.base),
        );
    }
}

impl RegExpBoilerplateDescription {
    pub unsafe fn BriefPrintDetails(this: *mut Self, os: *mut ostream) {
        // Note: keep boilerplate layout synced with JSRegExp layout.
        let isolate = GetCurrentIsolateForSandbox();
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                    &Brief::new_1(Self::data(this, isolate).base.base),
                ),
                c", ".as_ptr(),
            ),
            Self::flags(this),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeSharedClosureInfo {
    pub base: Struct,
    pub boilerplate_description_: TaggedMember_ObjectBoilerplateDescription,
    pub closure_feedback_cell_array_: TaggedMember_ClosureFeedbackCellArray,
    pub context_: TaggedMember_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescription {
    pub base: TaggedArrayBase_bc34,
    // length_ / optional_padding_ live in FixedArrayBase.
    pub backing_store_size_: TaggedMember_Smi,
    pub flags_: TaggedMember_Smi,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl ObjectBoilerplateDescription {
    pub const kMapRootIndex: RootIndex = root_index::kObjectBoilerplateDescriptionMap;

    pub const kElementsPerEntry: i32 = 2;

    #[inline]
    pub unsafe fn NameIndex(i: i32) -> i32 { i.wrapping_mul(Self::kElementsPerEntry) }

    #[inline]
    pub unsafe fn ValueIndex(i: i32) -> i32 { i.wrapping_mul(Self::kElementsPerEntry).wrapping_add(1) }

    #[inline]
    pub unsafe fn OffsetOfDataStart_ObjectBoilerplateDescription() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBoilerplateDescription {
    pub base: Struct,
    pub flags_: TaggedMember_Smi,
    pub constant_elements_: TaggedMember_FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBoilerplateDescription {
    pub base: Struct,
    pub data_: TrustedPointerMember_RegExpData_7_7,
    pub flags_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBoilerplate {
    pub base: Struct,
    pub arguments_count_: TaggedMember_Smi,
    pub static_properties_template_: TaggedMember_Object,
    pub static_elements_template_: TaggedMember_Object,
    pub static_computed_properties_: TaggedMember_FixedArray,
    pub instance_properties_template_: TaggedMember_Object,
    pub instance_elements_template_: TaggedMember_Object,
    pub instance_computed_properties_: TaggedMember_FixedArray,
}

pub type ClassBoilerplate_ValueKind = u32;
impl ClassBoilerplate {
    pub const kData: ClassBoilerplate_ValueKind = 0;
    pub const kGetter: ClassBoilerplate_ValueKind = 1;
    pub const kSetter: ClassBoilerplate_ValueKind = 2;
    pub const kAutoAccessor: ClassBoilerplate_ValueKind = 3;
}

pub type ClassBoilerplate_DefineClassArgumentsIndices = u32;
impl ClassBoilerplate {
    pub const kConstructorArgumentIndex: ClassBoilerplate_DefineClassArgumentsIndices = 1;
    pub const kPrototypeArgumentIndex: ClassBoilerplate_DefineClassArgumentsIndices = 2;
    pub const kFirstDynamicArgumentIndex: ClassBoilerplate_DefineClassArgumentsIndices = 3;

    pub const kMinimumClassPropertiesCount: i32 = 6;

    pub const kMinimumPrototypePropertiesCount: i32 = 1;
}
