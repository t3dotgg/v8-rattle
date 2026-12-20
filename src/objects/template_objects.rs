// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/template-objects-inl.h, src/objects/template-objects.cc, src/objects/template-objects.h

use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationType, MinimumCapacity, RELAXED_LOAD};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::Construct;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBaseArrayList};
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase, ObjectHashTableShapeBase,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_array::{JSArray, TemplateLiteralObject};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectDescription {
    pub base: Struct,
    pub raw_strings: TaggedMember<FixedArray>,
    pub cooked_strings: TaggedMember<FixedArray>,
}

impl TemplateObjectDescription {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        raw_strings: Tagged<FixedArray>,
        cooked_strings: Tagged<FixedArray>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).template_object_description_map());
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).raw_strings,
            witness,
            raw_strings,
        );
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).cooked_strings,
            witness,
            cooked_strings,
        );
    }
}

impl Construct<Tagged<FixedArray>, Tagged<FixedArray>> for TemplateObjectDescription {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        raw_strings: Tagged<FixedArray>,
        cooked_strings: Tagged<FixedArray>,
    ) {
        TemplateObjectDescription::construct(this, witness, raw_strings, cooked_strings)
    }
}

impl TemplateObjectDescription {
    #[inline]
    pub unsafe fn raw_strings(this: *const Self) -> Tagged<FixedArray> { (*this).raw_strings.load() }

    #[inline]
    pub unsafe fn cooked_strings(this: *const Self) -> Tagged<FixedArray> { (*this).cooked_strings.load() }
}

pub unsafe fn cached_template_matches(
    isolate: *mut Isolate,
    native_context: Tagged<NativeContext>,
    entry: Tagged<JSArray>,
    function_literal_id: i32,
    slot_id: i32,
    no_gc: PerThreadAssertScopeEmpty<false>,
) -> bool {
    if Context::is_js_array_template_literal_object_map(
        native_context.arrow() as *const Context,
        HeapObject::map(entry.arrow() as *const HeapObject),
    ) {
        let template_object =
            cast::<Tagged<JSArray>, Tagged<TemplateLiteralObject>, TemplateLiteralObject, JSArray>(entry);
        return TemplateLiteralObject::function_literal_id(template_object.arrow()) == function_literal_id
            && TemplateLiteralObject::slot_id(template_object.arrow()) == slot_id;
    }
    let entry_handle = DirectHandle::<JSArray>::with_object(entry, isolate);
    let cached_function_literal_id = cast::<TaggedObject, TaggedSmi, Smi, Object>(
        JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array(entry_handle),
            DirectHandle::<Name>::from_handle_symbol(
                FactoryBase::<Factory>::template_literal_function_literal_id_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ),
            ),
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        )
        .deref_object(),
    );
    if cached_function_literal_id.value() != function_literal_id {
        return false;
    }
    let cached_slot_id = cast::<TaggedObject, TaggedSmi, Smi, Object>(
        JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array(entry_handle),
            DirectHandle::<Name>::from_handle_symbol(
                FactoryBase::<Factory>::template_literal_slot_id_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        )
        .deref_object(),
    );
    if cached_slot_id.value() != slot_id {
        return false;
    }
    true
}

impl TemplateObjectDescription {
    pub unsafe fn get_template_object(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        description: DirectHandle<Self>,
        shared_info: DirectHandle<SharedFunctionInfo>,
        slot_id: i32,
    ) -> DirectHandle<JSArray> {
        let function_literal_id =
            SharedFunctionInfo::function_literal_id(shared_info.arrow().arrow().arrow(), RELAXED_LOAD);
        // Check the template weakmap to see if the template object already exists.
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let hash = ObjectHashTableShapeBase::hash(
            ReadOnlyRoots::from_isolate(isolate),
            DirectHandle::<Object>::from_direct_handle_script(script),
        ) as i32;
        let mut maybe_cached_templates = MaybeDirectHandle::<ArrayList>::new();
        if !is_undefined(Context::template_weakmap(native_context.arrow().arrow().arrow() as *const Context)) {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            // The no_gc keeps this safe, and gcmole is confused because
            // cached_template_matches calls JSReceiver::get_data_property.
            let mut template_weakmap =
                cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(
                    Context::template_weakmap(native_context.arrow().arrow().arrow() as *const Context),
                );
            let cached_templates_lookup =
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup_with_hash(
                    template_weakmap.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                    DirectHandle::<Object>::from_direct_handle_script(script),
                    hash,
                );
            if !is_the_hole_object(cached_templates_lookup) {
                let mut cached_templates =
                    cast::<TaggedObject, Tagged<ArrayList>, ArrayList, Object>(cached_templates_lookup);
                maybe_cached_templates =
                    MaybeDirectHandle::<ArrayList>::from_direct_handle(direct_handle_tagged::<
                        Tagged<ArrayList>,
                        ArrayList,
                    >(cached_templates, isolate));
                // Linear search over the cached template array list for a template
                // object matching the given function_literal_id + slot_id.
                // TODO(leszeks): Consider keeping this list sorted for faster lookup.
                let cached_templates_length =
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(cached_templates.arrow()));
                for i in 0..cached_templates_length {
                    let template_object = cast::<TaggedObject, Tagged<JSArray>, JSArray, Object>(
                        TaggedArrayBaseArrayList::get(cached_templates.arrow() as *const TaggedArrayBaseArrayList, i),
                    );
                    if cached_template_matches(
                        isolate,
                        native_context.deref(),
                        template_object,
                        function_literal_id,
                        slot_id,
                        no_gc,
                    ) {
                        return direct_handle_tagged::<Tagged<JSArray>, JSArray>(template_object, isolate);
                    }
                }
            }
        }
        // Create the raw object from the {raw_strings}.
        let raw_strings =
            DirectHandle::<FixedArray>::with_object(Self::raw_strings(description.arrow().arrow().arrow()), isolate);
        let cooked_strings =
            DirectHandle::<FixedArray>::with_object(Self::cooked_strings(description.arrow().arrow().arrow()), isolate);
        let template_object = Factory::new_js_array_for_template_literal_array(
            Isolate::factory(isolate),
            cooked_strings,
            raw_strings,
            function_literal_id,
            slot_id,
        );
        // Insert the template object into the cached template array list.
        let mut cached_templates = DirectHandle::<ArrayList>::new();
        if !maybe_cached_templates.to_handle(&raw mut cached_templates) {
            cached_templates = FactoryBase::<Factory>::new_array_list::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
            );
        }
        cached_templates = ArrayList::add_object(
            isolate,
            cached_templates,
            DirectHandle::<Object>::from_direct_handle_js_array(template_object),
            AllocationType::Young,
        );
        // Compare the cached_templates to the original maybe_cached_templates loaded
        // from the weakmap -- if it doesn't match, we need to update the weakmap.
        let mut old_cached_templates = DirectHandle::<ArrayList>::new();
        if !maybe_cached_templates.to_handle(&raw mut old_cached_templates)
            || old_cached_templates.deref().base.base.ne(cached_templates.deref().base.base)
        {
            let maybe_template_weakmap =
                Context::template_weakmap(native_context.arrow().arrow().arrow() as *const Context);
            let mut template_weakmap: Handle<EphemeronHashTable> = if is_undefined(maybe_template_weakmap) {
                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                    isolate,
                    1,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle::<Tagged<EphemeronHashTable>, EphemeronHashTable>(
                    cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(
                        maybe_template_weakmap,
                    ),
                    isolate,
                )
            };
            template_weakmap = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put_with_hash(
                isolate,
                template_weakmap,
                DirectHandle::<Object>::from_direct_handle_script(script),
                DirectHandle::<Object>::from_direct_handle_array_list(cached_templates),
                hash,
            );
            Context::set_template_weakmap(
                native_context.arrow().arrow().arrow() as *mut Context,
                template_weakmap.deref().base,
            );
        }
        // Check that the list is in the appropriate location on the weakmap, and
        // that the appropriate entry is in the right location in this list.
        template_object
    }
}
