// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/template-objects-inl.h, src/objects/template-objects.cc, src/objects/template-objects.h

use crate::include::v8_source_location::SourceLocation;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kRelaxedLoad};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase_ArrayList_Object_HeapObject};
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase, ObjectHashTableShapeBase,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_array::{JSArray, TemplateLiteralObject};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined_Tagged_HeapObject};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember_FixedArray;
use crate::src::roots::roots::ReadOnlyRoots;

impl TemplateObjectDescription {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        raw_strings: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        cooked_strings: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).template_object_description_map());
        TaggedMember_FixedArray::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).raw_strings_,
            witness,
            raw_strings,
        );
        TaggedMember_FixedArray::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).cooked_strings_,
            witness,
            cooked_strings,
        );
    }

    #[inline]
    pub unsafe fn raw_strings(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).raw_strings_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn cooked_strings(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).cooked_strings_.internal_load_const_2c95f()
    }
}

pub unsafe fn CachedTemplateMatches(
    isolate: *mut Isolate,
    native_context: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    entry: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
    function_literal_id: i32,
    slot_id: i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    if Context::is_js_array_template_literal_object_map(
        native_context.op_arrow() as *const Context,
        HeapObject::map(entry.op_arrow() as *const HeapObject),
    ) {
        let template_object = internal_Cast_T_SourceLocation_520_d1ea1::<JSArray, TemplateLiteralObject>(
            entry,
            SourceLocation::CurrentIfDebug(),
        );
        return TemplateLiteralObject::function_literal_id(template_object.op_arrow()) == function_literal_id
            && TemplateLiteralObject::slot_id(template_object.op_arrow()) == slot_id;
    }
    let entry_handle = DirectHandle::<JSArray>::internal_new_T_Isolate_ptr_439a9(entry, isolate);
    let cached_function_literal_id = Cast_Smi_Object_Tagged(
        JSReceiver::GetDataProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSArray>(entry_handle),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_template_literal_function_literal_id_symbol_5b798(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase<Factory>),
            ),
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        )
        .internal_op_deref_const_2e33d(),
        SourceLocation::CurrentIfDebug(),
    );
    if cached_function_literal_id.value() != function_literal_id {
        return false;
    }
    let cached_slot_id = Cast_Smi_Object_Tagged(
        JSReceiver::GetDataProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSArray>(entry_handle),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_template_literal_slot_id_symbol_01492(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        )
        .internal_op_deref_const_2e33d(),
        SourceLocation::CurrentIfDebug(),
    );
    if cached_slot_id.value() != slot_id {
        return false;
    }
    true
}

impl TemplateObjectDescription {
    pub unsafe fn GetTemplateObject(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        description: DirectHandle<Self>,
        shared_info: DirectHandle<SharedFunctionInfo>,
        slot_id: i32,
    ) -> DirectHandle<JSArray> {
        let function_literal_id = SharedFunctionInfo::function_literal_id(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            kRelaxedLoad,
        );
        // Check the template weakmap to see if the template object already exists.
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let hash = ObjectHashTableShapeBase::Hash(
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            DirectHandle::<Object>::new_T_669::<Script>(script),
        ) as i32;
        let mut maybe_cached_templates = MaybeDirectHandle::<ArrayList>::new();
        if !IsUndefined_Tagged_HeapObject(Context::template_weakmap(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
        )) {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            // The no_gc keeps this safe, and gcmole is confused because
            // CachedTemplateMatches calls JSReceiver::GetDataProperty.
            let mut template_weakmap = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<EphemeronHashTable>(
                Context::template_weakmap(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let cached_templates_lookup = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Lookup_DirectHandle_Object_i32_c339c(template_weakmap.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>, DirectHandle::<Object>::new_T_669::<Script>(script), hash);
            if !IsTheHole(cached_templates_lookup) {
                let mut cached_templates = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ArrayList>(
                    cached_templates_lookup,
                    SourceLocation::CurrentIfDebug(),
                );
                maybe_cached_templates = MaybeDirectHandle::<ArrayList>::new_T_259::<ArrayList>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ArrayList>(cached_templates, isolate),
                );
                // Linear search over the cached template array list for a template
                // object matching the given function_literal_id + slot_id.
                // TODO(leszeks): Consider keeping this list sorted for faster lookup.
                let cached_templates_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut ArrayList::ulength(cached_templates.op_arrow()),
                );
                for i in 0..cached_templates_length {
                    let template_object = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                        TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                            cached_templates.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                    if CachedTemplateMatches(
                        isolate,
                        native_context.internal_op_deref_const_6bcd5(),
                        template_object,
                        function_literal_id,
                        slot_id,
                        no_gc,
                    ) {
                        return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArray>(template_object, isolate);
                    }
                }
            }
        }
        // Create the raw object from the {raw_strings}.
        let raw_strings = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::raw_strings(description.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let cooked_strings = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::cooked_strings(description.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let template_object = Factory::NewJSArrayForTemplateLiteralArray(
            Isolate::factory(isolate),
            cooked_strings,
            raw_strings,
            function_literal_id,
            slot_id,
        );
        // Insert the template object into the cached template array list.
        let mut cached_templates = DirectHandle::<ArrayList>::new();
        if !maybe_cached_templates.internal_ToHandle_T_const_282_87837(&raw mut cached_templates) {
            cached_templates = FactoryBase::<Factory>::internal_NewArrayList_u32_AllocationType_e046a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
            );
        }
        cached_templates = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            cached_templates,
            DirectHandle::<Object>::new_T_669::<JSArray>(template_object),
            allocation_type::kYoung,
        );
        // Compare the cached_templates to the original maybe_cached_templates loaded
        // from the weakmap -- if it doesn't match, we need to update the weakmap.
        let mut old_cached_templates = DirectHandle::<ArrayList>::new();
        if !maybe_cached_templates.internal_ToHandle_T_const_282_87837(&raw mut old_cached_templates)
            || old_cached_templates
                .internal_op_deref_const_6bcd5()
                .base
                .base
                .op_ne::<1>(cached_templates.internal_op_deref_const_6bcd5().base.base)
        {
            let maybe_template_weakmap = Context::template_weakmap(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            );
            let mut template_weakmap: Handle<EphemeronHashTable> = if IsUndefined_Tagged_HeapObject(
                maybe_template_weakmap,
            ) {
                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__b68e6(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
            } else {
                internal_handle_T_Isolate_ptr_72_3c72b::<EphemeronHashTable>(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<EphemeronHashTable>(
                        maybe_template_weakmap,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            };
            template_weakmap = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Put_Isolate_ptr_Handle_EphemeronHashTable_DirectHan_6a0a2(isolate, template_weakmap, DirectHandle::<Object>::new_T_669::<Script>(script), DirectHandle::<Object>::new_T_669::<ArrayList>(cached_templates), hash);
            Context::set_template_weakmap(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                template_weakmap.internal_op_deref_const_a21ff().base,
            );
        }
        // Check that the list is in the appropriate location on the weakmap, and
        // that the appropriate entry is in the right location in this list.
        template_object
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectDescription {
    pub base: Struct,
    pub raw_strings_: TaggedMember_FixedArray,
    pub cooked_strings_: TaggedMember_FixedArray,
}
