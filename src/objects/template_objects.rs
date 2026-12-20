// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/template-objects-inl.h, src/objects/template-objects.cc, src/objects/template-objects.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kRelaxedLoad};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_ArrayList, DirectHandle_FixedArray, DirectHandle_JSArray, DirectHandle_JSReceiver, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_Script, DirectHandle_SharedFunctionInfo,
    DirectHandle_TemplateObjectDescription, Handle_EphemeronHashTable, direct_handle_ArrayList, direct_handle_JSArray,
    handle_EphemeronHashTable,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_ArrayList;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_5902, Cast_605f, Cast_ArrayList_Object_Tagged, Cast_JSArray_Object_Tagged, Cast_Script_HeapObject_Tagged,
    Cast_Smi_Object_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject};
use crate::src::objects::hash_table::{HashTable_0777, ObjectHashTableBase_9f5f, ObjectHashTableShapeBase};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_array::TemplateLiteralObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_JSArray, Tagged_NativeContext};
use crate::src::objects::tagged_field::TaggedMember_FixedArray;
use crate::src::roots::roots::ReadOnlyRoots;

impl TemplateObjectDescription {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        raw_strings: Tagged_FixedArray,
        cooked_strings: Tagged_FixedArray,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).template_object_description_map());
        TaggedMember_FixedArray::ctor(&raw mut (*this).raw_strings_, witness, raw_strings);
        TaggedMember_FixedArray::ctor(&raw mut (*this).cooked_strings_, witness, cooked_strings);
    }

    #[inline]
    pub unsafe fn raw_strings(this: *const Self) -> Tagged_FixedArray { (*this).raw_strings_.load() }

    #[inline]
    pub unsafe fn cooked_strings(this: *const Self) -> Tagged_FixedArray { (*this).cooked_strings_.load() }
}

pub unsafe fn CachedTemplateMatches(
    isolate: *mut Isolate,
    native_context: Tagged_NativeContext,
    entry: Tagged_JSArray,
    function_literal_id: i32,
    slot_id: i32,
    no_gc: DisallowGarbageCollection,
) -> bool {
    if Context::is_js_array_template_literal_object_map(
        native_context.op_arrow() as *const Context,
        HeapObject::map(&raw const (*entry.op_arrow()).base.base.base),
    ) {
        let template_object = Cast_5902(entry, SourceLocation::CurrentIfDebug());
        return TemplateLiteralObject::function_literal_id(template_object.op_arrow()) == function_literal_id
            && TemplateLiteralObject::slot_id(template_object.op_arrow()) == slot_id;
    }
    let entry_handle = DirectHandle_JSArray::new_Tagged_JSArray(entry, isolate);
    let cached_function_literal_id = Cast_Smi_Object_Tagged(
        JSReceiver::GetDataProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(entry_handle),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::template_literal_function_literal_id_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            AllowAllocation::new(true),
        )
        .op_deref(),
        SourceLocation::CurrentIfDebug(),
    );
    if cached_function_literal_id.value() != function_literal_id {
        return false;
    }
    let cached_slot_id = Cast_Smi_Object_Tagged(
        JSReceiver::GetDataProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(entry_handle),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::template_literal_slot_id_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            AllowAllocation::new(true),
        )
        .op_deref(),
        SourceLocation::CurrentIfDebug(),
    );
    if cached_slot_id.value() != slot_id {
        return false;
    }
    true
}

impl TemplateObjectDescription {
    // static
    pub unsafe fn GetTemplateObject(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        description: DirectHandle_TemplateObjectDescription,
        shared_info: DirectHandle_SharedFunctionInfo,
        slot_id: i32,
    ) -> DirectHandle_JSArray {
        let function_literal_id =
            SharedFunctionInfo::function_literal_id(shared_info.op_arrow().op_arrow().op_arrow(), kRelaxedLoad);
        // Check the template weakmap to see if the template object already exists.
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let hash = ObjectHashTableShapeBase::Hash(
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            DirectHandle_Object::new_Script_DirectHandle_Script(script),
        ) as i32;
        let mut maybe_cached_templates = MaybeDirectHandle_ArrayList::new();
        if !IsUndefined_Tagged_HeapObject(Context::template_weakmap(
            native_context.op_arrow().op_arrow().op_arrow() as *const Context
        )) {
            let no_gc = DisallowGarbageCollection::new();
            // The no_gc keeps this safe, and gcmole is confused because
            // CachedTemplateMatches calls JSReceiver::GetDataProperty.
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut template_weakmap = Cast_605f(
                Context::template_weakmap(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
                SourceLocation::CurrentIfDebug(),
            );
            let cached_templates_lookup = ObjectHashTableBase_9f5f::Lookup_i32(
                template_weakmap.op_arrow() as *mut ObjectHashTableBase_9f5f,
                DirectHandle_Object::new_Script_DirectHandle_Script(script),
                hash,
            );
            if !IsTheHole(cached_templates_lookup) {
                let mut cached_templates =
                    Cast_ArrayList_Object_Tagged(cached_templates_lookup, SourceLocation::CurrentIfDebug());
                maybe_cached_templates =
                    MaybeDirectHandle_ArrayList::new_ArrayList(direct_handle_ArrayList(cached_templates, isolate));
                // Linear search over the cached template array list for a template
                // object matching the given function_literal_id + slot_id.
                // TODO(leszeks): Consider keeping this list sorted for faster lookup.
                let cached_templates_length =
                    *SafeHeapObjectSize::base_value_a903e(&mut ArrayList::ulength(cached_templates.op_arrow()));
                for i in 0..cached_templates_length {
                    let template_object = Cast_JSArray_Object_Tagged(
                        TaggedArrayBase_ArrayList_Object_HeapObject::get(
                            cached_templates.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                    if CachedTemplateMatches(
                        isolate,
                        native_context.op_deref(),
                        template_object,
                        function_literal_id,
                        slot_id,
                        no_gc,
                    ) {
                        return direct_handle_JSArray(template_object, isolate);
                    }
                }
            }
        }
        // Create the raw object from the {raw_strings}.
        let raw_strings = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::raw_strings(description.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let cooked_strings = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::cooked_strings(description.op_arrow().op_arrow().op_arrow()),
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
        let mut cached_templates = DirectHandle_ArrayList::new();
        if !maybe_cached_templates.ToHandle_ArrayList(&raw mut cached_templates) {
            cached_templates = FactoryBase_Factory::NewArrayList(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
            );
        }
        cached_templates = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            cached_templates,
            DirectHandle_Object::new_JSArray_DirectHandle_JSArray(template_object),
            allocation_type::kYoung,
        );
        // Compare the cached_templates to the original maybe_cached_templates loaded
        // from the weakmap -- if it doesn't match, we need to update the weakmap.
        let mut old_cached_templates = DirectHandle_ArrayList::new();
        if !maybe_cached_templates.ToHandle_ArrayList(&raw mut old_cached_templates)
            || old_cached_templates.op_deref().base.base.op_ne_1_usize(cached_templates.op_deref().base.base)
        {
            let maybe_template_weakmap =
                Context::template_weakmap(native_context.op_arrow().op_arrow().op_arrow() as *const Context);
            let mut template_weakmap = Handle_EphemeronHashTable::new();
            if IsUndefined_Tagged_HeapObject(maybe_template_weakmap) {
                template_weakmap =
                    HashTable_0777::New_Isolate(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
            } else {
                template_weakmap = handle_EphemeronHashTable(
                    Cast_605f(maybe_template_weakmap, SourceLocation::CurrentIfDebug()),
                    isolate,
                );
            }
            template_weakmap = ObjectHashTableBase_9f5f::Put_i32(
                isolate,
                template_weakmap,
                DirectHandle_Object::new_Script_DirectHandle_Script(script),
                DirectHandle_Object::new_ArrayList(cached_templates),
                hash,
            );
            Context::set_template_weakmap(
                native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                template_weakmap.op_deref().base,
            );
        }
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
