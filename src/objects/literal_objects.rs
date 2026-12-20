// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/literal-objects-inl.h, src/objects/literal-objects.cc, src/objects/literal-objects.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast::{AstNode, ClassLiteral, ClassLiteralProperty, Literal};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BitField_PromiseState_0_2, BitField_u32_2_29, base_kShift_185f4, base_kShift_e82a8};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_f628d, base_CmpEQImpl_T_T_424_f7a63};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, AllocationType, ReleaseStoreTag, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kReleaseStore,
};
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_Smi, direct_handle_Smi_LocalIsolate_ptr, handle_Smi,
    handle_Smi_LocalIsolate_ptr, indirect_handle_Isolate_ptr, indirect_handle_LocalIsolate_ptr,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, Cast_Smi_Smi_Tagged, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryShape,
    kIsOrderedDictionaryType,
};
use crate::src::objects::elements_kind::{ElementsKind, ElementsKindToString};
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_bc34, kDefaultMode, kMaxCapacity,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, IsAccessorInfo, IsAccessorPair};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    ACCESSOR_GETTER, ACCESSOR_SETTER, AccessorComponent, Brief, Object, UPDATE_WRITE_BARRIER, op_shl,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, PropertyAttributes, PropertyDetails, PropertyKind, READ_ONLY, kMaxNumberOfDescriptors,
    property_cell_type, property_kind,
};
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Struct};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_ClosureFeedbackCellArray, TaggedMember_Context, TaggedMember_FixedArray, TaggedMember_FixedArrayBase,
    TaggedMember_Object, TaggedMember_ObjectBoilerplateDescription, TaggedMember_Smi,
};
use crate::src::objects::union::Union_Smi_d88a;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::kRegExpDataTrustedPointerTag;
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

impl ObjectBoilerplateDescription {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    //
    // ObjectBoilerplateDescription
    //

    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        boilerplate: u32,
        backing_store_size: u32,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let capacity = boilerplate.wrapping_mul(Self::kElementsPerEntry as u32);
        let _cmp = CmpLEImpl_u32_u32(capacity, kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        // Note we explicitly do NOT canonicalize to the
        // empty_object_boilerplate_description here since `flags` may be modified
        // even on empty descriptions.

        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(
            TaggedArrayBase_bc34::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_1daf7(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_flags(result.internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_backing_store_size(result.internal_op_arrow_const_e867b().op_arrow(), backing_store_size as i32);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bc34::internal_RawFieldOfFirstElement_const_0d451(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_bc34,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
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
    ) -> Handle<Self> {
        let capacity = boilerplate.wrapping_mul(Self::kElementsPerEntry as u32);
        let _cmp = CmpLEImpl_u32_u32(capacity, kMaxCapacity);
        rt::check!(_cmp, V8_Fatal, c"capacity <= kMaxCapacity");
        // Note we explicitly do NOT canonicalize to the
        // empty_object_boilerplate_description here since `flags` may be modified
        // even on empty descriptions.

        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(
            TaggedArrayBase_bc34::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_3635b(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_flags(result.internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_backing_store_size(result.internal_op_arrow_const_e867b().op_arrow(), backing_store_size as i32);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bc34::internal_RawFieldOfFirstElement_const_0d451(
                result.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_bc34,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(
                ReadOnlyRoots::new_LocalIsolate_ptr(isolate).undefined_value(),
            ),
            capacity as usize,
        );
        result
    }

    /// Number of boilerplate properties and properties with computed names.
    #[inline]
    pub unsafe fn backing_store_size(this: *const Self) -> i32 {
        (*this).backing_store_size_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_backing_store_size(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).backing_store_size_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// ObjectLiteral::Flags for nested object literals.
    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).flags_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn name(this: *const Self, index: i32) -> internal_Tagged_351e1<Union_Smi_d88a, Tagged_Object> {
        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<Union_Smi_d88a>(
            TaggedArrayBase_bc34::internal_get_u32_const_e474e(
                this as *const TaggedArrayBase_bc34,
                Self::NameIndex(index) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self, index: i32) -> Tagged_Object {
        TaggedArrayBase_bc34::internal_get_u32_const_e474e(
            this as *const TaggedArrayBase_bc34,
            Self::ValueIndex(index) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_key_value(
        this: *mut Self,
        index: i32,
        key: internal_Tagged_351e1<Union_Smi_d88a, Tagged_Object>,
        value: Tagged_Object,
    ) {
        TaggedArrayBase_bc34::internal_set_u32_Tagged_Object_WriteBarrierMode_06527(
            this as *mut TaggedArrayBase_bc34,
            Self::NameIndex(index) as u32,
            key.base,
            kDefaultMode,
        );
        TaggedArrayBase_bc34::internal_set_u32_Tagged_Object_WriteBarrierMode_06527(
            this as *mut TaggedArrayBase_bc34,
            Self::ValueIndex(index) as u32,
            value,
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_bc34::internal_set_u32_Tagged_Object_WriteBarrierMode_06527(
            this as *mut TaggedArrayBase_bc34,
            Self::ValueIndex(index) as u32,
            value,
            kDefaultMode,
        );
    }

    /// TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn boilerplate_properties_count(this: *const Self) -> i32 {
        let cap = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TaggedArrayBase_bc34::internal_capacity_const_fcddd(this as *const TaggedArrayBase_bc34),
        );
        (cap / Self::kElementsPerEntry as u32) as i32
    }
}

impl ClassBoilerplate {
    //
    // ClassBoilerplate
    //

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        arguments_count: i32,
        static_properties_template: Tagged_Object,
        static_elements_template: Tagged_Object,
        static_computed_properties: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        instance_properties_template: Tagged_Object,
        instance_elements_template: Tagged_Object,
        instance_computed_properties: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).class_boilerplate_map());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).arguments_count_,
            Smi::FromInt(arguments_count),
        );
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
        TaggedMember_FixedArray::internal_ctor_AllocationWitness_ref_T_b078b(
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
        TaggedMember_FixedArray::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).instance_computed_properties_,
            witness,
            instance_computed_properties,
        );
    }

    #[inline]
    pub unsafe fn static_properties_template(this: *const Self) -> Tagged_Object {
        (*this).static_properties_template_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn static_elements_template(this: *const Self) -> Tagged_Object {
        (*this).static_elements_template_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn static_computed_properties(
        this: *const Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).static_computed_properties_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn instance_properties_template(this: *const Self) -> Tagged_Object {
        (*this).instance_properties_template_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn instance_elements_template(this: *const Self) -> Tagged_Object {
        (*this).instance_elements_template_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn instance_computed_properties(
        this: *const Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).instance_computed_properties_.internal_load_const_2c95f()
    }
}

impl ArrayBoilerplateDescription {
    //
    // ArrayBoilerplateDescription
    //

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        elements_kind: ElementsKind,
        constant_values: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).array_boilerplate_description_map());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).flags_, Smi::FromInt(elements_kind as i32));
        TaggedMember_FixedArrayBase::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).constant_elements_,
            witness,
            constant_values,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Tagged_Smi { (*this).flags_.internal_load_const_f32e3() }

    #[inline]
    pub unsafe fn constant_elements(this: *const Self) -> internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject> {
        (*this).constant_elements_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { Self::flags(this).value() as ElementsKind }
}

impl RegExpBoilerplateDescription {
    //
    // RegExpBoilerplateDescription
    //

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        data: internal_Tagged_c3d49<RegExpData, Tagged_HeapObject>,
        flags: Tagged_Smi,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).regexp_boilerplate_description_map());
        TrustedPointerMember::<RegExpData>::ctor_AllocationWitness_ref_Tagged_RegExpData(
            &raw mut (*this).data_,
            witness,
            data,
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).flags_, flags);
    }

    #[inline]
    pub unsafe fn data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<RegExpData, Tagged_HeapObject> {
        TrustedPointerMember::<RegExpData>::internal_load_IsolateForSandbox_const_10bbf::<
            { kRegExpDataTrustedPointerTag },
        >(&raw const (*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_.internal_load_const_f32e3().value() }
}

impl PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        boilerplate_description: internal_Tagged_c3d49<ObjectBoilerplateDescription, Tagged_HeapObject>,
        closure_feedback_cell_array: internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject>,
        context: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).prototype_shared_closure_info_map());
        TaggedMember_ObjectBoilerplateDescription::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).boilerplate_description_,
            witness,
            boilerplate_description,
        );
        TaggedMember_ClosureFeedbackCellArray::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).closure_feedback_cell_array_,
            witness,
            closure_feedback_cell_array,
        );
        TaggedMember_Context::internal_ctor_AllocationWitness_ref_T_b078b(&raw mut (*this).context_, witness, context);
    }

    #[inline]
    pub unsafe fn boilerplate_description(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ObjectBoilerplateDescription, Tagged_HeapObject> {
        (*this).boilerplate_description_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject> {
        (*this).closure_feedback_cell_array_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        (*this).context_.internal_load_const_2c95f()
    }
}

/// The enumeration order index in the property details is unused if they are
/// stored in a SwissNameDictionary or NumberDictionary (because they handle
/// property ordering differently). We then use this dummy value instead.
pub const kDummyEnumerationIndex: i32 = 0;

#[inline]
pub unsafe fn EncodeComputedEntry(value_kind: ClassBoilerplate_ValueKind, key_index: u32) -> i32 {
    let flags = (BitField_PromiseState_0_2::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(value_kind)
        | BitField_u32_2_29::base_encode_u32_83011::<{ BitField_u32_2_29::base_kMax_ff26d }, { base_kShift_e82a8 }>(
            key_index,
        )) as i32;
    flags
}

pub unsafe fn SetAccessorPlaceholderIndices(
    pair: internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>,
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
    pair: internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>,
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
    descriptor_array_template: DirectHandle<DescriptorArray>,
    name: DirectHandle<Name>,
    value_kind: ClassBoilerplate_ValueKind,
    value: DirectHandle<Object>,
) {
    let entry = DescriptorArray::Search(
        descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        name.internal_op_deref_const_6bcd5(),
        DescriptorArray::number_of_descriptors(
            descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) as i32,
        false,
    );
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        rt::local!(d, Descriptor);
        Descriptor::ctor(d);
        if value_kind == ClassBoilerplate::kData {
            *d = Descriptor::DataConstant(name, value, DONT_ENUM);
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
            );
            *d = Descriptor::AccessorConstant(name, DirectHandle::<Object>::new_T_669::<AccessorPair>(pair), DONT_ENUM);
        }
        DescriptorArray::Append(descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(), d);
    } else {
        // Entry found, update it.

        let sorted_index = DescriptorArray::GetDetails(
            descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
        )
        .pointer();
        if value_kind == ClassBoilerplate::kData {
            let mut d = Descriptor::DataConstant(name, value, DONT_ENUM);
            Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
            DescriptorArray::Set(
                descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry,
                &raw mut d,
            );
        } else {
            let raw_accessor = DescriptorArray::GetStrongValue(
                descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry,
            );
            let pair: internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject> = if IsAccessorPair(raw_accessor) {
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    raw_accessor,
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                let new_pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                let mut d = Descriptor::AccessorConstant(
                    name,
                    DirectHandle::<Object>::new_T_669::<AccessorPair>(new_pair),
                    DONT_ENUM,
                );
                Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
                DescriptorArray::Set(
                    descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    entry,
                    &raw mut d,
                );
                new_pair.internal_op_deref_const_6bcd5()
            };
            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                pair,
                value_kind,
                Cast_Smi_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
                kReleaseStore,
            );
        }
    }
}

pub unsafe fn AddToDescriptorArrayTemplate_LocalIsolate(
    isolate: *mut LocalIsolate,
    descriptor_array_template: DirectHandle<DescriptorArray>,
    name: DirectHandle<Name>,
    value_kind: ClassBoilerplate_ValueKind,
    value: DirectHandle<Object>,
) {
    let entry = DescriptorArray::Search(
        descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        name.internal_op_deref_const_6bcd5(),
        DescriptorArray::number_of_descriptors(
            descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) as i32,
        false,
    );
    // TODO(ishell): deduplicate properties at AST level, this will allow us to
    // avoid creation of closures that will be overwritten anyway.
    if entry.is_not_found() {
        // Entry not found, add new one.
        rt::local!(d, Descriptor);
        Descriptor::ctor(d);
        if value_kind == ClassBoilerplate::kData {
            *d = Descriptor::DataConstant(name, value, DONT_ENUM);
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<LocalFactory>::internal_NewAccessorPair_e89a6(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
            );
            *d = Descriptor::AccessorConstant(name, DirectHandle::<Object>::new_T_669::<AccessorPair>(pair), DONT_ENUM);
        }
        DescriptorArray::Append(descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(), d);
    } else {
        // Entry found, update it.

        let sorted_index = DescriptorArray::GetDetails(
            descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
        )
        .pointer();
        if value_kind == ClassBoilerplate::kData {
            let mut d = Descriptor::DataConstant(name, value, DONT_ENUM);
            Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
            DescriptorArray::Set(
                descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry,
                &raw mut d,
            );
        } else {
            let raw_accessor = DescriptorArray::GetStrongValue(
                descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry,
            );
            let pair: internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject> = if IsAccessorPair(raw_accessor) {
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    raw_accessor,
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                let new_pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<LocalFactory>::internal_NewAccessorPair_e89a6(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
                let mut d = Descriptor::AccessorConstant(
                    name,
                    DirectHandle::<Object>::new_T_669::<AccessorPair>(new_pair),
                    DONT_ENUM,
                );
                Descriptor::SetSortedKeyIndex(&raw mut d, sorted_index);
                DescriptorArray::Set(
                    descriptor_array_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    entry,
                    &raw mut d,
                );
                new_pair.internal_op_deref_const_6bcd5()
            };
            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                pair,
                value_kind,
                Cast_Smi_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
                kReleaseStore,
            );
        }
    }
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_NameDictionary(
    isolate: *mut Isolate,
    dictionary: Handle<NameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle<NameDictionary> {
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::AddNoUpdateNextEnumerationIndex_Isolate_Handle(
        isolate, dictionary, name, value, details, entry_out,
    )
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate_Handle_NameDictionary(
    isolate: *mut LocalIsolate,
    dictionary: Handle<NameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle<NameDictionary> {
    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::AddNoUpdateNextEnumerationIndex_LocalIsolate_Handle(
        isolate, dictionary, name, value, details, entry_out,
    )
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_SwissNameDictionary(
    isolate: *mut Isolate,
    dictionary: Handle<SwissNameDictionary>,
    name: DirectHandle<Name>,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> Handle<SwissNameDictionary> {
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
    dictionary: Handle<NumberDictionary>,
    element: u32,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> DirectHandle<NumberDictionary> {
    // NumberDictionary does not maintain the enumeration order, so it's
    // a normal Add().
    DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(
        Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_Isolate_Handle(
            isolate, dictionary, element, value, details, entry_out,
        ),
    )
}

pub unsafe fn DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate(
    isolate: *mut LocalIsolate,
    dictionary: Handle<NumberDictionary>,
    element: u32,
    value: DirectHandle<Object>,
    details: PropertyDetails,
    entry_out: *mut InternalIndex,
) -> DirectHandle<NumberDictionary> {
    // NumberDictionary does not maintain the enumeration order, so it's
    // a normal Add().
    DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(
        Dictionary::<NumberDictionary, NumberDictionaryShape>::Add_LocalIsolate_Handle(
            isolate, dictionary, element, value, details, entry_out,
        ),
    )
}

pub unsafe fn DictionaryUpdateMaxNumberKey(dictionary: DirectHandle<NumberDictionary>, element: u32) {
    NumberDictionary::UpdateMaxNumberKey(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        element,
        DirectHandle::<JSObject>::new(),
    );
    NumberDictionary::set_requires_slow_elements(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
    dictionary: Handle<NameDictionary>,
    key: Handle<Name>,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
        { NameDictionaryShape::kMatchNeedsHoleCheck },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
    >(
        dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
        isolate,
        DirectHandle::<Name>::internal_new_T_674_f08ef(key),
    );
    let is_elements_dictionary = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind != ClassBoilerplate::kData { property_kind::kAccessor } else { property_kind::kData },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        let value_handle: DirectHandle<Object> = if value_kind == ClassBoilerplate::kData {
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(value, isolate))
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            DirectHandle::<Object>::new_T_669::<AccessorPair>(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(
            DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_NameDictionary(
                isolate,
                dictionary,
                DirectHandle::<Name>::internal_new_T_674_f08ef(key),
                value_handle,
                details,
                &raw mut entry,
            ),
        );
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<NameDictionary, NameDictionary>(
            dict.internal_op_deref_const_6bcd5(),
            dictionary.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                DirectHandle<Name>,
                { NameDictionary::kEntryDetailsIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let existing_value = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
            { NameDictionary::kEntryValueIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            entry,
        );
        if value_kind == ClassBoilerplate::kData {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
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
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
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
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            )
                            .internal_op_deref_const_a21ff()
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
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details =
                            Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                                DirectHandle<Name>,
                                { NameDictionary::kEntryDetailsIndex },
                                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                                {
                                    HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd
                                },
                            >(
                                dictionary.internal_op_arrow_const_e867b().op_arrow()
                                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                                entry,
                            );
                        details = details.set_index(enum_order_computed);
                        Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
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
                        Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::kData) ends here
            if IsAccessorPair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut updated = false;
                match value_kind {
                    ClassBoilerplate::kAutoAccessor => {
                        let existing_get_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                        let existing_set_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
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
                                Smi::FromInt(
                                    Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1),
                                ),
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                        let component: AccessorComponent =
                            if value_kind == ClassBoilerplate::kGetter { ACCESSOR_GETTER } else { ACCESSOR_SETTER };
                        let existing_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                        if existing_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                            property_kind::kAccessor,
                            DONT_ENUM,
                            PropertyDetails::kConstIfDictConstnessTracking,
                            enum_order_computed,
                        );
                        Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    }
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                SetAccessorPlaceholderIndices(pair.internal_op_deref_const_6bcd5(), value_kind, value);
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kAccessor,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dictionary.internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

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
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                }
            }
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_Isolate_NumberDictionary_u32(
    isolate: *mut Isolate,
    dictionary: Handle<NumberDictionary>,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable::<NumberDictionary, NumberDictionaryShape>::FindEntry::<
        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
    >(
        dictionary.internal_op_arrow_const_e867b().op_arrow()
            as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
        isolate,
        key,
    );
    let is_elements_dictionary = true;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind != ClassBoilerplate::kData { property_kind::kAccessor } else { property_kind::kData },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        let value_handle: DirectHandle<Object> = if value_kind == ClassBoilerplate::kData {
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(value, isolate))
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            DirectHandle::<Object>::new_T_669::<AccessorPair>(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DictionaryAddNoUpdateNextEnumerationIndex_Isolate(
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
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<NumberDictionary, NumberDictionary>(
            dict.internal_op_deref_const_6bcd5(),
            dictionary.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
        DictionaryUpdateMaxNumberKey(DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                u32,
                { NumberDictionary::kEntryDetailsIndex },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
            >(
                dictionary.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let existing_value = Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
            { NumberDictionary::kEntryValueIndex },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
            entry,
        );
        if value_kind == ClassBoilerplate::kData {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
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
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                        { NumberDictionary::kEntryValueIndex },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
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
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            )
                            .internal_op_deref_const_a21ff()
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
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry);
                        details = details.set_index(enum_order_computed);
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                        { NumberDictionary::kEntryValueIndex },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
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
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::kData) ends here
            if IsAccessorPair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut updated = false;
                match value_kind {
                    ClassBoilerplate::kAutoAccessor => {
                        let existing_get_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                        let existing_set_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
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
                                Smi::FromInt(
                                    Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1),
                                ),
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                        let component: AccessorComponent =
                            if value_kind == ClassBoilerplate::kGetter { ACCESSOR_GETTER } else { ACCESSOR_SETTER };
                        let existing_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                        if existing_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                            property_kind::kAccessor,
                            DONT_ENUM,
                            PropertyDetails::kConstIfDictConstnessTracking,
                            enum_order_computed,
                        );
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    }
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                SetAccessorPlaceholderIndices(pair.internal_op_deref_const_6bcd5(), value_kind, value);
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kAccessor,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                    { NumberDictionary::kEntryValueIndex },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                >(
                    dictionary.internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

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
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                }
            }
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_Isolate_7f62(
    isolate: *mut Isolate,
    dictionary: Handle<SwissNameDictionary>,
    key: Handle<Name>,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = SwissNameDictionary::FindEntry_Isolate_DirectHandle_Object(
        dictionary.internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(key),
    );
    let is_elements_dictionary = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if SwissNameDictionary::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind != ClassBoilerplate::kData { property_kind::kAccessor } else { property_kind::kData },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        let value_handle: DirectHandle<Object> = if value_kind == ClassBoilerplate::kData {
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(value, isolate))
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            DirectHandle::<Object>::new_T_669::<AccessorPair>(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle::<SwissNameDictionary>::internal_new_T_674_f08ef(
            DictionaryAddNoUpdateNextEnumerationIndex_Isolate_Handle_SwissNameDictionary(
                isolate,
                dictionary,
                DirectHandle::<Name>::internal_new_T_674_f08ef(key),
                value_handle,
                details,
                &raw mut entry,
            ),
        );
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<SwissNameDictionary, SwissNameDictionary>(
            dict.internal_op_deref_const_6bcd5(),
            dictionary.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if SwissNameDictionary::kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            SwissNameDictionary::DetailsAt_InternalIndex(dictionary.internal_op_arrow_const_e867b().op_arrow(), entry)
                .dictionary_index()
        };
        let enum_order_computed: i32 = if SwissNameDictionary::kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let existing_value = SwissNameDictionary::ValueAt(dictionary.internal_op_arrow_const_e867b().op_arrow(), entry);
        if value_kind == ClassBoilerplate::kData {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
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
                    SwissNameDictionary::DetailsAtPut_InternalIndex(
                        dictionary.internal_op_arrow_const_e867b().op_arrow(),
                        entry,
                        details,
                    );
                    SwissNameDictionary::ValueAtPut_InternalIndex(
                        dictionary.internal_op_arrow_const_e867b().op_arrow(),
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
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            )
                            .internal_op_deref_const_a21ff()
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
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = SwissNameDictionary::DetailsAt_InternalIndex(
                            dictionary.internal_op_arrow_const_e867b().op_arrow(),
                            entry,
                        );
                        details = details.set_index(enum_order_computed);
                        SwissNameDictionary::DetailsAtPut_InternalIndex(
                            dictionary.internal_op_arrow_const_e867b().op_arrow(),
                            entry,
                            details,
                        );
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    SwissNameDictionary::DetailsAtPut_InternalIndex(
                        dictionary.internal_op_arrow_const_e867b().op_arrow(),
                        entry,
                        details,
                    );
                    SwissNameDictionary::ValueAtPut_InternalIndex(
                        dictionary.internal_op_arrow_const_e867b().op_arrow(),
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
                        SwissNameDictionary::DetailsAtPut_InternalIndex(
                            dictionary.internal_op_arrow_const_e867b().op_arrow(),
                            entry,
                            details,
                        );
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::kData) ends here
            if IsAccessorPair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut updated = false;
                match value_kind {
                    ClassBoilerplate::kAutoAccessor => {
                        let existing_get_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                        let existing_set_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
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
                                Smi::FromInt(
                                    Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1),
                                ),
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                        let component: AccessorComponent =
                            if value_kind == ClassBoilerplate::kGetter { ACCESSOR_GETTER } else { ACCESSOR_SETTER };
                        let existing_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                        if existing_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                            property_kind::kAccessor,
                            DONT_ENUM,
                            PropertyDetails::kConstIfDictConstnessTracking,
                            enum_order_computed,
                        );
                        SwissNameDictionary::DetailsAtPut_InternalIndex(
                            dictionary.internal_op_arrow_const_e867b().op_arrow(),
                            entry,
                            details,
                        );
                    }
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewAccessorPair_f605e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                SetAccessorPlaceholderIndices(pair.internal_op_deref_const_6bcd5(), value_kind, value);
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kAccessor,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                SwissNameDictionary::DetailsAtPut_InternalIndex(
                    dictionary.internal_op_arrow_const_e867b().op_arrow(),
                    entry,
                    details,
                );
                SwissNameDictionary::ValueAtPut_InternalIndex(
                    dictionary.internal_op_arrow_const_e867b().op_arrow(),
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                );
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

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
                    SwissNameDictionary::DetailsAtPut_InternalIndex(
                        dictionary.internal_op_arrow_const_e867b().op_arrow(),
                        entry,
                        details,
                    );
                }
            }
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_LocalIsolate_cf62(
    isolate: *mut LocalIsolate,
    dictionary: Handle<NameDictionary>,
    key: Handle<Name>,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_LocalIsolate_DirectHandle_Name(
        dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
        isolate,
        DirectHandle::<Name>::internal_new_T_674_f08ef(key),
    );
    let is_elements_dictionary = false;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind != ClassBoilerplate::kData { property_kind::kAccessor } else { property_kind::kData },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        let value_handle: DirectHandle<Object> = if value_kind == ClassBoilerplate::kData {
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi_LocalIsolate_ptr(value, isolate))
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<LocalFactory>::internal_NewAccessorPair_e89a6(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            DirectHandle::<Object>::new_T_669::<AccessorPair>(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(
            DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate_Handle_NameDictionary(
                isolate,
                dictionary,
                DirectHandle::<Name>::internal_new_T_674_f08ef(key),
                value_handle,
                details,
                &raw mut entry,
            ),
        );
        // It is crucial to avoid dictionary reallocations because it may remove
        // potential gaps in enumeration indices values that are necessary for
        // inserting computed properties into right places in the enumeration order.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<NameDictionary, NameDictionary>(
            dict.internal_op_deref_const_6bcd5(),
            dictionary.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                DirectHandle<Name>,
                { NameDictionary::kEntryDetailsIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let existing_value = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
            { NameDictionary::kEntryValueIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            entry,
        );
        if value_kind == ClassBoilerplate::kData {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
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
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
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
                            FactoryBase::<LocalFactory>::internal_null_value_1d5d2(
                                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                            )
                            .internal_op_deref_const_a21ff()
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
                            FactoryBase::<LocalFactory>::internal_null_value_1d5d2(
                                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details =
                            Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                                DirectHandle<Name>,
                                { NameDictionary::kEntryDetailsIndex },
                                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                                {
                                    HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd
                                },
                            >(
                                dictionary.internal_op_arrow_const_e867b().op_arrow()
                                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                                entry,
                            );
                        details = details.set_index(enum_order_computed);
                        Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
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
                        Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::kData) ends here
            if IsAccessorPair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut updated = false;
                match value_kind {
                    ClassBoilerplate::kAutoAccessor => {
                        let existing_get_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                        let existing_set_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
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
                                Smi::FromInt(
                                    Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1),
                                ),
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                        let component: AccessorComponent =
                            if value_kind == ClassBoilerplate::kGetter { ACCESSOR_GETTER } else { ACCESSOR_SETTER };
                        let existing_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                        if existing_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                            property_kind::kAccessor,
                            DONT_ENUM,
                            PropertyDetails::kConstIfDictConstnessTracking,
                            enum_order_computed,
                        );
                        Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                    }
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<LocalFactory>::internal_NewAccessorPair_e89a6(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
                SetAccessorPlaceholderIndices(pair.internal_op_deref_const_6bcd5(), value_kind, value);
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kAccessor,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dictionary.internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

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
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry, details);
                }
            }
        }
    }
}

pub unsafe fn AddToDictionaryTemplate_LocalIsolate_2e47(
    isolate: *mut LocalIsolate,
    dictionary: Handle<NumberDictionary>,
    key: u32,
    key_index: i32,
    value_kind: ClassBoilerplate_ValueKind,
    value: Tagged_Smi,
) {
    let mut entry = HashTable::<NumberDictionary, NumberDictionaryShape>::FindEntry_LocalIsolate(
        dictionary.internal_op_arrow_const_e867b().op_arrow()
            as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
        isolate,
        key,
    );
    let is_elements_dictionary = true;
    if entry.is_not_found() {
        // Entry not found, add new one.
        let enum_order: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            if value_kind != ClassBoilerplate::kData { property_kind::kAccessor } else { property_kind::kData },
            DONT_ENUM,
            PropertyDetails::kConstIfDictConstnessTracking,
            enum_order,
        );
        let value_handle: DirectHandle<Object> = if value_kind == ClassBoilerplate::kData {
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi_LocalIsolate_ptr(value, isolate))
        } else {
            let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<LocalFactory>::internal_NewAccessorPair_e89a6(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                ),
            );
            SetAccessorPlaceholderIndices(
                pair.internal_op_deref_const_6bcd5(),
                value_kind,
                Cast_Smi_Smi_Tagged(value, SourceLocation::CurrentIfDebug()),
            );
            DirectHandle::<Object>::new_T_669::<AccessorPair>(pair)
        };
        // Add value to the dictionary without updating next enumeration index.
        let dict = DictionaryAddNoUpdateNextEnumerationIndex_LocalIsolate(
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
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<NumberDictionary, NumberDictionary>(
            dict.internal_op_deref_const_6bcd5(),
            dictionary.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*dict == *dictionary");
        DictionaryUpdateMaxNumberKey(DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(dictionary), key);
    } else {
        // Entry found, update it.
        let enum_order_existing: i32 = if kIsOrderedDictionaryType {
            kDummyEnumerationIndex
        } else {
            Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                u32,
                { NumberDictionary::kEntryDetailsIndex },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
            >(
                dictionary.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                entry,
            )
            .dictionary_index()
        };
        let enum_order_computed: i32 = if kIsOrderedDictionaryType || is_elements_dictionary {
            kDummyEnumerationIndex
        } else {
            ComputeEnumerationIndex(key_index)
        };
        let existing_value = Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
            { NumberDictionary::kEntryValueIndex },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
            entry,
        );
        if value_kind == ClassBoilerplate::kData {
            // Computed value is a normal method.
            if IsAccessorPair(existing_value) {
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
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
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                        { NumberDictionary::kEntryValueIndex },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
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
                            FactoryBase::<LocalFactory>::internal_null_value_1d5d2(
                                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                            )
                            .internal_op_deref_const_a21ff()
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
                            FactoryBase::<LocalFactory>::internal_null_value_1d5d2(
                                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                } else {
                    // One of the following cases holds:
                    // The computed method was defined before ...
                    // 1.) the getter and setter, both of which are defined,
                    // 2.) the getter, and the setter isn't defined,
                    // 3.) the setter, and the getter isn't defined.
                    // Therefore, the computed value is overwritten, receiving the
                    // computed property's enum index.
                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.
                        let mut details = Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry);
                        details = details.set_index(enum_order_computed);
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    }
                }
            } else {
                // if (existing_value.IsAccessorPair()) ends here
                if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                    // Overwrite existing value because it was defined before the computed
                    // one (AccessorInfo "length" and "name" properties are always defined
                    // before).
                    let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                        property_kind::kData,
                        DONT_ENUM,
                        PropertyDetails::kConstIfDictConstnessTracking,
                        enum_order_existing,
                    );
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                        { NumberDictionary::kEntryValueIndex },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                        { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                    >(
                        dictionary.internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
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
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    }
                }
            }
        } else {
            // if (value_kind == ClassBoilerplate::kData) ends here
            if IsAccessorPair(existing_value) {
                // Update respective component of existing AccessorPair.
                let current_pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    existing_value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut updated = false;
                match value_kind {
                    ClassBoilerplate::kAutoAccessor => {
                        let existing_get_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_GETTER));
                        let existing_set_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), ACCESSOR_SETTER));
                        if existing_get_component_index < key_index && existing_set_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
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
                                Smi::FromInt(
                                    Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(value.base)).wrapping_add(1),
                                ),
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    ClassBoilerplate::kGetter | ClassBoilerplate::kSetter => {
                        let component: AccessorComponent =
                            if value_kind == ClassBoilerplate::kGetter { ACCESSOR_GETTER } else { ACCESSOR_SETTER };
                        let existing_component_index =
                            GetExistingValueIndex(AccessorPair::get(current_pair.op_arrow(), component));
                        if existing_component_index < key_index {
                            SetAccessorPlaceholderIndices_ReleaseStoreTag(
                                current_pair,
                                value_kind,
                                value,
                                kReleaseStore,
                            );
                            updated = true;
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                if !updated {
                    // The existing accessor property overwrites the computed one, update
                    // its enumeration order accordingly.

                    if !is_elements_dictionary {
                        // The enum index is unused by elements dictionaries,
                        // which is why we don't need to update the property details if
                        // |is_elements_dictionary| holds.

                        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                            property_kind::kAccessor,
                            DONT_ENUM,
                            PropertyDetails::kConstIfDictConstnessTracking,
                            enum_order_computed,
                        );
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                    }
                }
            } else if !IsSmi_Tagged_Object(existing_value) || Smi::ToInt(existing_value) < key_index {
                // Overwrite the existing data property because it was defined before
                // the computed accessor property.
                let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                    FactoryBase::<LocalFactory>::internal_NewAccessorPair_e89a6(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                    ),
                );
                SetAccessorPlaceholderIndices(pair.internal_op_deref_const_6bcd5(), value_kind, value);
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kAccessor,
                    DONT_ENUM,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    enum_order_existing,
                );
                Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                    { NumberDictionary::kEntryValueIndex },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                >(
                    dictionary.internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                    entry,
                    Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                // The computed accessor property appears before the existing data
                // property. Set the existing entry's enum index to that of the
                // computed one.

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
                    Dictionary::<NumberDictionary, NumberDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<u32, { NumberDictionary::kEntryDetailsIndex }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 }, { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 }>(dictionary.internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, entry, details);
                }
            }
        }
    }
}

/// Helper class that eases building of a properties, elements and computed
/// properties templates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDescriptor<IsolateT> {
    pub property_slack_: i32,
    pub property_count_: i32,
    pub next_enumeration_index_: i32,
    pub element_count_: i32,
    pub computed_count_: i32,
    pub current_computed_index_: u32,
    pub descriptor_array_template_: Handle<DescriptorArray>,
    /// Is either a NameDictionary or SwissNameDictionary.
    pub properties_dictionary_template_: Handle<HeapObject>,
    pub elements_dictionary_template_: Handle<NumberDictionary>,
    pub computed_properties_: Handle<FixedArray>,
    /// This temporary handle is used for storing to descriptor array.
    pub temp_handle_: Handle<Object>,
    pub _of: std::marker::PhantomData<IsolateT>,
}

impl<IsolateT: Copy> ObjectDescriptor<IsolateT> {
    #[inline]
    pub unsafe fn IncComputedCount(this: *mut Self) {
        (*this).computed_count_ = (*this).computed_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn IncPropertiesCount(this: *mut Self) {
        (*this).property_count_ = (*this).property_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn IncElementsCount(this: *mut Self) { (*this).element_count_ = (*this).element_count_.wrapping_add(1); }

    #[inline]
    pub unsafe fn new(property_slack: i32) -> Self {
        Self {
            property_slack_: property_slack,
            property_count_: 0,
            next_enumeration_index_: PropertyDetails::kInitialIndex,
            element_count_: 0,
            computed_count_: 0,
            current_computed_index_: 0,
            descriptor_array_template_: Handle::<DescriptorArray>::new(),
            properties_dictionary_template_: Handle::<HeapObject>::new(),
            elements_dictionary_template_: Handle::<NumberDictionary>::new(),
            computed_properties_: Handle::<FixedArray>::new(),
            temp_handle_: Handle::<Object>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn HasDictionaryProperties(this: *const Self) -> bool {
        (*this).computed_count_ > 0
            || (*this).property_count_.wrapping_add((*this).property_slack_) > kMaxNumberOfDescriptors
    }

    #[inline]
    pub unsafe fn properties_template(this: *const Self) -> Handle<Object> {
        if Self::HasDictionaryProperties(this) {
            Handle::<Object>::new_T_172::<HeapObject>((*this).properties_dictionary_template_)
        } else {
            internal_Cast_T_SourceLocation_520_d4b93::<DescriptorArray, Object>(
                (*this).descriptor_array_template_,
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    #[inline]
    pub unsafe fn elements_template(this: *const Self) -> Handle<NumberDictionary> {
        (*this).elements_dictionary_template_
    }

    #[inline]
    pub unsafe fn computed_properties(this: *const Self) -> Handle<FixedArray> { (*this).computed_properties_ }

    #[inline]
    pub unsafe fn AddComputed(this: *mut Self, value_kind: ClassBoilerplate_ValueKind, key_index: i32) {
        let value_index = key_index.wrapping_add(1);
        Self::UpdateNextEnumerationIndex(this, value_index);
        let flags = EncodeComputedEntry(value_kind, key_index as u32);
        TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            (*this).computed_properties_.internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            {
                let v_1 = (*this).current_computed_index_;
                (*this).current_computed_index_ = v_1.wrapping_add(1);
                v_1
            },
            Smi::FromInt(flags),
        );
    }

    #[inline]
    pub unsafe fn UpdateNextEnumerationIndex(this: *mut Self, value_index: i32) {
        let current_index = ComputeEnumerationIndex(value_index);
        (*this).next_enumeration_index_ = current_index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self, isolate: *mut IsolateT) {
        if Self::HasDictionaryProperties(this) {
            BaseNameDictionary::<NameDictionary, NameDictionaryShape>::set_next_enumeration_index(
                Self::properties_dictionary_template(this).internal_op_arrow_const_e867b().op_arrow()
                    as *mut BaseNameDictionary<NameDictionary, NameDictionaryShape>,
                (*this).next_enumeration_index_,
            );
        }
    }

    #[inline]
    pub unsafe fn properties_dictionary_template(this: *const Self) -> Handle<NameDictionary> {
        internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, NameDictionary>(
            (*this).properties_dictionary_template_,
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl ObjectDescriptor<Isolate> {
    #[inline]
    pub unsafe fn CreateTemplates(this: *mut Self, isolate: *mut Isolate) {
        let factory = Isolate::factory(isolate);
        (*this).descriptor_array_template_ =
            FactoryBase::<Factory>::internal_empty_descriptor_array_f51e2(factory as *mut FactoryBase<Factory>);
        (*this).properties_dictionary_template_ = Handle::<HeapObject>::new_T_172::<NameDictionary>(
            FactoryBase::<Factory>::internal_empty_property_dictionary_ff794(factory as *mut FactoryBase<Factory>),
        );
        if (*this).property_count_ != 0 || (*this).computed_count_ != 0 || (*this).property_slack_ != 0 {
            if Self::HasDictionaryProperties(this) {
                let need_space_for =
                    (*this).property_count_.wrapping_add((*this).computed_count_).wrapping_add((*this).property_slack_);
                (*this).properties_dictionary_template_ =
                    Handle::<HeapObject>::new_T_172::<NameDictionary>(NameDictionary::New_Isolate(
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
            HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(isolate, (*this).element_count_.wrapping_add((*this).computed_count_) as u32, allocation_type::kOld, USE_DEFAULT_MINIMUM_CAPACITY)
        } else {
            FactoryBase::<Factory>::internal_empty_slow_element_dictionary_1b9e8(factory as *mut FactoryBase<Factory>)
        };
        (*this).computed_properties_ = if (*this).computed_count_ != 0 {
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                (*this).computed_count_ as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
        } else {
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(factory as *mut FactoryBase<Factory>)
        };
        (*this).temp_handle_ = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::zero(), isolate));
    }

    #[inline]
    pub unsafe fn AddConstant(
        this: *mut Self,
        isolate: *mut Isolate,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attribs: PropertyAttributes,
    ) {
        let is_accessor = IsAccessorInfo(value.internal_op_deref_const_1a7e3());
        if Self::HasDictionaryProperties(this) {
            let kind: PropertyKind = if is_accessor { property_kind::kAccessor } else { property_kind::kData };
            let enum_order = (*this).next_enumeration_index_;
            (*this).next_enumeration_index_ = enum_order.wrapping_add(1);
            let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                kind,
                attribs,
                property_cell_type::kNoCell,
                enum_order,
            );
            (*this).properties_dictionary_template_ = Handle::<HeapObject>::new_T_172::<NameDictionary>(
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
            DescriptorArray::Append(
                (*this).descriptor_array_template_.internal_op_arrow_const_e867b().op_arrow(),
                &raw mut d,
            );
        }
    }

    #[inline]
    pub unsafe fn AddNamedProperty(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Handle<Name>,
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
            Handle::<Object>::PatchValue_Tagged_Object(
                &raw mut (*this).temp_handle_,
                Tagged_Object::new_TaggedImpl_1_usize(value.base),
            );
            AddToDescriptorArrayTemplate_Isolate(
                isolate,
                DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef((*this).descriptor_array_template_),
                DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                value_kind,
                DirectHandle::<Object>::internal_new_T_674_f08ef((*this).temp_handle_),
            );
        }
    }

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

impl ObjectDescriptor<LocalIsolate> {
    #[inline]
    pub unsafe fn CreateTemplates_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) {
        let factory = LocalIsolate::factory(isolate);
        (*this).descriptor_array_template_ = FactoryBase::<LocalFactory>::internal_empty_descriptor_array_9faf9(
            factory as *mut FactoryBase<LocalFactory>,
        );
        (*this).properties_dictionary_template_ = Handle::<HeapObject>::new_T_172::<NameDictionary>(
            FactoryBase::<LocalFactory>::internal_empty_property_dictionary_99bab(
                factory as *mut FactoryBase<LocalFactory>,
            ),
        );
        if (*this).property_count_ != 0 || (*this).computed_count_ != 0 || (*this).property_slack_ != 0 {
            if Self::HasDictionaryProperties(this) {
                let need_space_for =
                    (*this).property_count_.wrapping_add((*this).computed_count_).wrapping_add((*this).property_slack_);
                (*this).properties_dictionary_template_ =
                    Handle::<HeapObject>::new_T_172::<NameDictionary>(NameDictionary::New_LocalIsolate(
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
            HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_LocalIsolate_LocalIsolate_ptr_u32_AllocationType_MinimumCapa_86cdf(isolate, (*this).element_count_.wrapping_add((*this).computed_count_) as u32, allocation_type::kOld, USE_DEFAULT_MINIMUM_CAPACITY)
        } else {
            FactoryBase::<LocalFactory>::internal_empty_slow_element_dictionary_7d24e(
                factory as *mut FactoryBase<LocalFactory>,
            )
        };
        (*this).computed_properties_ = if (*this).computed_count_ != 0 {
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                factory as *mut FactoryBase<LocalFactory>,
                (*this).computed_count_ as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
        } else {
            FactoryBase::<LocalFactory>::internal_empty_fixed_array_a6cf8(factory as *mut FactoryBase<LocalFactory>)
        };
        (*this).temp_handle_ = Handle::<Object>::new_T_172::<Smi>(handle_Smi_LocalIsolate_ptr(Smi::zero(), isolate));
    }

    #[inline]
    pub unsafe fn AddConstant_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attribs: PropertyAttributes,
    ) {
        let is_accessor = IsAccessorInfo(value.internal_op_deref_const_1a7e3());
        if Self::HasDictionaryProperties(this) {
            let kind: PropertyKind = if is_accessor { property_kind::kAccessor } else { property_kind::kData };
            let enum_order = (*this).next_enumeration_index_;
            (*this).next_enumeration_index_ = enum_order.wrapping_add(1);
            let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                kind,
                attribs,
                property_cell_type::kNoCell,
                enum_order,
            );
            (*this).properties_dictionary_template_ = Handle::<HeapObject>::new_T_172::<NameDictionary>(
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
            DescriptorArray::Append(
                (*this).descriptor_array_template_.internal_op_arrow_const_e867b().op_arrow(),
                &raw mut d,
            );
        }
    }

    #[inline]
    pub unsafe fn AddNamedProperty_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        name: Handle<Name>,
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
            Handle::<Object>::PatchValue_Tagged_Object(
                &raw mut (*this).temp_handle_,
                Tagged_Object::new_TaggedImpl_1_usize(value.base),
            );
            AddToDescriptorArrayTemplate_LocalIsolate(
                isolate,
                DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef((*this).descriptor_array_template_),
                DirectHandle::<Name>::internal_new_T_674_f08ef(name),
                value_kind,
                DirectHandle::<Object>::internal_new_T_674_f08ef((*this).temp_handle_),
            );
        }
    }

    #[inline]
    pub unsafe fn AddIndexedProperty_LocalIsolate_ptr(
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

impl ClassBoilerplate {
    pub unsafe fn AddToPropertiesTemplate_Isolate_NameDictionary(
        isolate: *mut Isolate,
        dictionary: Handle<NameDictionary>,
        name: Handle<Name>,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_Isolate_cf98(isolate, dictionary, name, key_index, value_kind, value);
    }

    pub unsafe fn AddToPropertiesTemplate_Isolate_SwissNameDictionary(
        isolate: *mut Isolate,
        dictionary: Handle<SwissNameDictionary>,
        name: Handle<Name>,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_Isolate_7f62(isolate, dictionary, name, key_index, value_kind, value);
    }

    pub unsafe fn AddToPropertiesTemplate_LocalIsolate_NameDictionary(
        isolate: *mut LocalIsolate,
        dictionary: Handle<NameDictionary>,
        name: Handle<Name>,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_LocalIsolate_cf62(isolate, dictionary, name, key_index, value_kind, value);
    }

    pub unsafe fn AddToElementsTemplate_Isolate(
        isolate: *mut Isolate,
        dictionary: Handle<NumberDictionary>,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_Isolate_NumberDictionary_u32(isolate, dictionary, key, key_index, value_kind, value);
    }

    pub unsafe fn AddToElementsTemplate_LocalIsolate(
        isolate: *mut LocalIsolate,
        dictionary: Handle<NumberDictionary>,
        key: u32,
        key_index: i32,
        value_kind: ClassBoilerplate_ValueKind,
        value: Tagged_Smi,
    ) {
        AddToDictionaryTemplate_LocalIsolate_2e47(isolate, dictionary, key, key_index, value_kind, value);
    }

    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        expr: *mut ClassLiteral,
        allocation: AllocationType,
    ) -> Handle<Self> {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        let mut scope = HandleScope::new(isolate);
        let _scope = rt::guard(&raw mut scope);
        let factory = Isolate::factory(isolate);
        let mut static_desc = ObjectDescriptor::<Isolate>::new(Self::kMinimumClassPropertiesCount);
        let mut instance_desc = ObjectDescriptor::<Isolate>::new(Self::kMinimumPrototypePropertiesCount);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::public_members(expr)) {
            let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::public_members(expr), i);
            let desc: *mut ObjectDescriptor<Isolate> =
                if ClassLiteralProperty::is_static(property) { &raw mut static_desc } else { &raw mut instance_desc };
            if (*property).base.is_computed_name() {
                if ClassLiteralProperty::kind(property) != ClassLiteralProperty::FIELD {
                    ObjectDescriptor::<Isolate>::IncComputedCount(desc);
                }
            } else if Literal::IsPropertyName(AstNode::AsLiteral((*property).base.key() as *mut AstNode)) {
                ObjectDescriptor::<Isolate>::IncPropertiesCount(desc);
            } else {
                ObjectDescriptor::<Isolate>::IncElementsCount(desc);
            }
            i = i.wrapping_add(1);
        }
        //
        // Initialize class object template.
        //
        ObjectDescriptor::<Isolate>::CreateTemplates(&raw mut static_desc, isolate);
        // Add length_accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<Isolate>::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::function_length_accessor(
                factory,
            )),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<Isolate>::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::function_name_accessor(factory)),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        ObjectDescriptor::<Isolate>::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::function_prototype_accessor(
                factory,
            )),
            attribs,
        );
        let class_positions = DirectHandle::<ClassPositions>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewClassPositions_i32_i32_84c13(
                factory as *mut FactoryBase<Factory>,
                ClassLiteral::start_position(expr),
                ClassLiteral::end_position(expr),
            ),
        );
        ObjectDescriptor::<Isolate>::AddConstant(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_class_positions_symbol_6dc81(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<ClassPositions>(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        ObjectDescriptor::<Isolate>::CreateTemplates(&raw mut instance_desc, isolate);
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::kConstructorArgumentIndex as i32).base),
            isolate,
        );
        ObjectDescriptor::<Isolate>::AddConstant(
            &raw mut instance_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::kFirstDynamicArgumentIndex as i32;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::public_members(expr)) {
            'next: {
                let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::public_members(expr), i);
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
                let desc: *mut ObjectDescriptor<Isolate> = if ClassLiteralProperty::is_static(property) {
                    &raw mut static_desc
                } else {
                    &raw mut instance_desc
                };
                if (*property).base.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2); // Computed name and value indices.
                    ObjectDescriptor::<Isolate>::AddComputed(desc, value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let mut index: u32 = 0;
                if Literal::AsArrayIndex(key_literal, &raw mut index) {
                    ObjectDescriptor::<Isolate>::AddIndexedProperty(desc, isolate, index, value_kind, value_index);
                } else {
                    let name = Handle::<String_>::new_T_172::<InternalizedString>(AstRawString::string(
                        Literal::AsRawPropertyName(key_literal),
                    ));
                    ObjectDescriptor::<Isolate>::AddNamedProperty(
                        desc,
                        isolate,
                        Handle::<Name>::new_T_172::<String_>(name),
                        value_kind,
                        value_index,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        ObjectDescriptor::<Isolate>::Finalize(&raw mut static_desc, isolate);
        ObjectDescriptor::<Isolate>::Finalize(&raw mut instance_desc, isolate);
        let result = indirect_handle_Isolate_ptr::<Self>(
            FactoryBase::<Factory>::New_ClassBoilerplate_0003(
                factory as *mut FactoryBase<Factory>,
                allocation,
                &raw mut dynamic_argument_index,
                &mut ObjectDescriptor::<Isolate>::properties_template(&raw const static_desc),
                &mut ObjectDescriptor::<Isolate>::elements_template(&raw const static_desc),
                &mut ObjectDescriptor::<Isolate>::computed_properties(&raw const static_desc),
                &mut ObjectDescriptor::<Isolate>::properties_template(&raw const instance_desc),
                &mut ObjectDescriptor::<Isolate>::elements_template(&raw const instance_desc),
                &mut ObjectDescriptor::<Isolate>::computed_properties(&raw const instance_desc),
            ),
            isolate,
        );
        HandleScope::internal_CloseAndEscape_T_254_d0f9d::<Self>(&raw mut scope, result)
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        expr: *mut ClassLiteral,
        allocation: AllocationType,
    ) -> Handle<Self> {
        // Create a non-caching handle scope to ensure that the temporary handle used
        // by ObjectDescriptor for passing Smis around does not corrupt handle cache
        // in CanonicalHandleScope.
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(scope, isolate);
        let _scope = rt::guard(scope);
        let factory = LocalIsolate::factory(isolate);
        let mut static_desc = ObjectDescriptor::<LocalIsolate>::new(Self::kMinimumClassPropertiesCount);
        let mut instance_desc = ObjectDescriptor::<LocalIsolate>::new(Self::kMinimumPrototypePropertiesCount);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::public_members(expr)) {
            let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::public_members(expr), i);
            let desc: *mut ObjectDescriptor<LocalIsolate> =
                if ClassLiteralProperty::is_static(property) { &raw mut static_desc } else { &raw mut instance_desc };
            if (*property).base.is_computed_name() {
                if ClassLiteralProperty::kind(property) != ClassLiteralProperty::FIELD {
                    ObjectDescriptor::<LocalIsolate>::IncComputedCount(desc);
                }
            } else if Literal::IsPropertyName(AstNode::AsLiteral((*property).base.key() as *mut AstNode)) {
                ObjectDescriptor::<LocalIsolate>::IncPropertiesCount(desc);
            } else {
                ObjectDescriptor::<LocalIsolate>::IncElementsCount(desc);
            }
            i = i.wrapping_add(1);
        }
        //
        // Initialize class object template.
        //
        ObjectDescriptor::<LocalIsolate>::CreateTemplates_LocalIsolate_ptr(&raw mut static_desc, isolate);
        // Add length_accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<LocalIsolate>::AddConstant_LocalIsolate_ptr(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_length_string_45855(factory as *mut FactoryBase<LocalFactory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(LocalFactory::function_length_accessor(factory)),
            attribs,
        );
        // Add name_accessor.
        // All classes, even anonymous ones, have a name accessor.
        let attribs = DONT_ENUM | READ_ONLY;
        ObjectDescriptor::<LocalIsolate>::AddConstant_LocalIsolate_ptr(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_name_string_60141(factory as *mut FactoryBase<LocalFactory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(LocalFactory::function_name_accessor(factory)),
            attribs,
        );
        // Add prototype_accessor.
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        ObjectDescriptor::<LocalIsolate>::AddConstant_LocalIsolate_ptr(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_prototype_string_a6f0c(factory as *mut FactoryBase<LocalFactory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(LocalFactory::function_prototype_accessor(factory)),
            attribs,
        );
        let class_positions = DirectHandle::<ClassPositions>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewClassPositions_i32_i32_71f35(
                factory as *mut FactoryBase<LocalFactory>,
                ClassLiteral::start_position(expr),
                ClassLiteral::end_position(expr),
            ),
        );
        ObjectDescriptor::<LocalIsolate>::AddConstant_LocalIsolate_ptr(
            &raw mut static_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<LocalFactory>::internal_class_positions_symbol_d820b(
                    factory as *mut FactoryBase<LocalFactory>,
                ),
            ),
            DirectHandle::<Object>::new_T_669::<ClassPositions>(class_positions),
            DONT_ENUM,
        );
        //
        // Initialize prototype object template.
        //
        ObjectDescriptor::<LocalIsolate>::CreateTemplates_LocalIsolate_ptr(&raw mut instance_desc, isolate);
        let value = DirectHandle::<Object>::new_Tagged_Object_LocalIsolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Self::kConstructorArgumentIndex as i32).base),
            isolate,
        );
        ObjectDescriptor::<LocalIsolate>::AddConstant_LocalIsolate_ptr(
            &raw mut instance_desc,
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_constructor_string_45aa6(
                    factory as *mut FactoryBase<LocalFactory>,
                ),
            ),
            value,
            DONT_ENUM,
        );
        //
        // Fill in class boilerplate.
        //
        let mut dynamic_argument_index = Self::kFirstDynamicArgumentIndex as i32;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::public_members(expr)) {
            'next: {
                let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::public_members(expr), i);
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
                let desc: *mut ObjectDescriptor<LocalIsolate> = if ClassLiteralProperty::is_static(property) {
                    &raw mut static_desc
                } else {
                    &raw mut instance_desc
                };
                if (*property).base.is_computed_name() {
                    let computed_name_index = value_index;
                    dynamic_argument_index = dynamic_argument_index.wrapping_add(2); // Computed name and value indices.
                    ObjectDescriptor::<LocalIsolate>::AddComputed(desc, value_kind, computed_name_index);
                    break 'next;
                }
                dynamic_argument_index = dynamic_argument_index.wrapping_add(1);
                let key_literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let mut index: u32 = 0;
                if Literal::AsArrayIndex(key_literal, &raw mut index) {
                    ObjectDescriptor::<LocalIsolate>::AddIndexedProperty_LocalIsolate_ptr(
                        desc,
                        isolate,
                        index,
                        value_kind,
                        value_index,
                    );
                } else {
                    let name = Handle::<String_>::new_T_172::<InternalizedString>(AstRawString::string(
                        Literal::AsRawPropertyName(key_literal),
                    ));
                    ObjectDescriptor::<LocalIsolate>::AddNamedProperty_LocalIsolate_ptr(
                        desc,
                        isolate,
                        Handle::<Name>::new_T_172::<String_>(name),
                        value_kind,
                        value_index,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        ObjectDescriptor::<LocalIsolate>::Finalize(&raw mut static_desc, isolate);
        ObjectDescriptor::<LocalIsolate>::Finalize(&raw mut instance_desc, isolate);
        let result = indirect_handle_LocalIsolate_ptr::<Self>(
            FactoryBase::<LocalFactory>::New_ClassBoilerplate_6d0b(
                factory as *mut FactoryBase<LocalFactory>,
                allocation,
                &raw mut dynamic_argument_index,
                &mut ObjectDescriptor::<LocalIsolate>::properties_template(&raw const static_desc),
                &mut ObjectDescriptor::<LocalIsolate>::elements_template(&raw const static_desc),
                &mut ObjectDescriptor::<LocalIsolate>::computed_properties(&raw const static_desc),
                &mut ObjectDescriptor::<LocalIsolate>::properties_template(&raw const instance_desc),
                &mut ObjectDescriptor::<LocalIsolate>::elements_template(&raw const instance_desc),
                &mut ObjectDescriptor::<LocalIsolate>::computed_properties(&raw const instance_desc),
            ),
            isolate,
        );
        LocalHandleScope::CloseAndEscape_ClassBoilerplate_Handle(scope, result)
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
            &Brief::new::<1>(Self::constant_elements(this).base.base),
        );
    }
}

impl RegExpBoilerplateDescription {
    /// Dispatched behavior.
    pub unsafe fn BriefPrintDetails(this: *mut Self, os: *mut ostream) {
        // Note: keep boilerplate layout synced with JSRegExp layout.
        let isolate = GetCurrentIsolateForSandbox();
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                    &Brief::new::<1>(Self::data(this, isolate).base.base),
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
    /// length_ / optional_padding_ live in FixedArrayBase.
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
    pub data_: TrustedPointerMember<RegExpData>,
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
    /// The index of a first dynamic argument passed to Runtime::kDefineClass
    /// function. The dynamic arguments are consist of method closures and
    /// computed property names.
    pub const kFirstDynamicArgumentIndex: ClassBoilerplate_DefineClassArgumentsIndices = 3;

    pub const kMinimumClassPropertiesCount: i32 = 6;

    pub const kMinimumPrototypePropertiesCount: i32 = 1;
}
