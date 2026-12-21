// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/template-objects-inl.h, src/objects/template-objects.cc, src/objects/template-objects.h

use crate::src::base::strong_alias::AllowAllocation;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, MinimumCapacity, RELAXED_LOAD};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase, ObjectHashTableShapeBase,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_array::{JSArray, TemplateLiteralObject};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectDescription {
    pub base: Struct,
    pub raw_strings: TaggedMember<FixedArray>,
    pub cooked_strings: TaggedMember<FixedArray>,
}

rt::derives!(TemplateObjectDescription, base: Struct);

impl TemplateObjectDescription {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        raw_strings: Tagged<FixedArray>,
        cooked_strings: Tagged<FixedArray>,
    ) {
        Struct::construct(self, witness.roots().template_object_description_map());
        self.raw_strings.construct_with_witness(witness, raw_strings);
        self.cooked_strings.construct_with_witness(witness, cooked_strings);
    }

    #[inline]
    pub unsafe fn raw_strings(&self) -> Tagged<FixedArray> { self.raw_strings.load() }

    #[inline]
    pub unsafe fn cooked_strings(&self) -> Tagged<FixedArray> { self.cooked_strings.load() }
}

pub unsafe fn cached_template_matches(
    isolate: Ptr<Isolate>,
    native_context: Tagged<NativeContext>,
    entry: Tagged<JSArray>,
    function_literal_id: i32,
    slot_id: i32,
    no_gc: DisallowGarbageCollection,
) -> bool {
    if native_context.is_js_array_template_literal_object_map(entry.map()) {
        let template_object = cast::<TemplateLiteralObject, JSArray, _, Tagged<TemplateLiteralObject>>(entry);
        return template_object.function_literal_id() == function_literal_id && template_object.slot_id() == slot_id;
    }
    let entry_handle = <DirectHandle<JSArray>>::with_object(entry, isolate);
    let cached_function_literal_id = cast::<Smi, Object, _, TaggedSmi>(
        JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_array(entry_handle),
            DirectHandle::from_handle_symbol(isolate.factory().template_literal_function_literal_id_symbol()),
            AllowAllocation::new(true),
        )
        .deref_object(),
    );
    if cached_function_literal_id.value() != function_literal_id {
        return false;
    }
    let cached_slot_id = cast::<Smi, Object, _, TaggedSmi>(
        JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_array(entry_handle),
            DirectHandle::from_handle_symbol(isolate.factory().template_literal_slot_id_symbol()),
            AllowAllocation::new(true),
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
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<NativeContext>,
        description: DirectHandle<Self>,
        shared_info: DirectHandle<SharedFunctionInfo>,
        slot_id: i32,
    ) -> DirectHandle<JSArray> {
        let function_literal_id = shared_info.function_literal_id(RELAXED_LOAD);
        // Check the template weakmap to see if the template object already exists.
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
            isolate,
        );
        let hash = ObjectHashTableShapeBase::hash(
            ReadOnlyRoots::from_isolate(isolate),
            DirectHandle::from_direct_handle_script(script),
        ) as i32;
        let mut maybe_cached_templates = MaybeDirectHandle::<ArrayList>::new();
        if !is_undefined(native_context.template_weakmap()) {
            let no_gc = DisallowGarbageCollection::new();
            // The no_gc keeps this safe, and gcmole is confused because
            // cached_template_matches calls JSReceiver::get_data_property.
            let mut template_weakmap = cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(
                native_context.template_weakmap(),
            );
            let cached_templates_lookup =
                template_weakmap.lookup_with_hash(DirectHandle::from_direct_handle_script(script), hash);
            if !is_the_hole_object(cached_templates_lookup) {
                let mut cached_templates = cast::<ArrayList, Object, _, Tagged<ArrayList>>(cached_templates_lookup);
                maybe_cached_templates =
                    MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<ArrayList, _, Handle_2<ArrayList>>(
                        cached_templates,
                        isolate,
                    ));
                // Linear search over the cached template array list for a template
                // object matching the given function_literal_id + slot_id.
                // TODO(leszeks): Consider keeping this list sorted for faster lookup.
                let cached_templates_length = *Ptr::to(&mut cached_templates.ulength()).value_move();
                for i in 0..cached_templates_length {
                    let template_object = cast::<JSArray, Object, _, Tagged<JSArray>>(cached_templates.get(i));
                    if cached_template_matches(
                        isolate,
                        native_context.deref(),
                        template_object,
                        function_literal_id,
                        slot_id,
                        no_gc,
                    ) {
                        return direct_handle_tagged(template_object, isolate);
                    }
                }
            }
        }
        // Create the raw object from the {raw_strings}.
        let raw_strings = <DirectHandle<FixedArray>>::with_object(description.raw_strings(), isolate);
        let cooked_strings = <DirectHandle<FixedArray>>::with_object(description.cooked_strings(), isolate);
        let template_object = isolate.factory().new_js_array_for_template_literal_array(
            cooked_strings,
            raw_strings,
            function_literal_id,
            slot_id,
        );
        // Insert the template object into the cached template array list.
        let mut cached_templates = <DirectHandle<ArrayList>>::new();
        if !maybe_cached_templates.to_handle(cached_templates.p()) {
            cached_templates = isolate.factory().new_array_list::<Isolate>(1, AllocationType::Young);
        }
        cached_templates = ArrayList::add_object(
            isolate,
            cached_templates,
            DirectHandle::from_direct_handle_js_array(template_object),
            AllocationType::Young,
        );
        // Compare the cached_templates to the original maybe_cached_templates loaded
        // from the weakmap -- if it doesn't match, we need to update the weakmap.
        let mut old_cached_templates = <DirectHandle<ArrayList>>::new();
        if !maybe_cached_templates.to_handle(old_cached_templates.p())
            || old_cached_templates.deref().base.base.ne(cached_templates.deref().base.base)
        {
            let maybe_template_weakmap = native_context.template_weakmap();
            let mut template_weakmap: Handle_2<EphemeronHashTable> = if is_undefined(maybe_template_weakmap) {
                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                    isolate,
                    1,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle::<_, Handle_2<EphemeronHashTable>>(
                    cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(maybe_template_weakmap),
                    isolate,
                )
            };
            template_weakmap = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put_with_hash(
                isolate,
                template_weakmap,
                DirectHandle::from_direct_handle_script(script),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_array_list(cached_templates),
                hash,
            );
            native_context.set_template_weakmap(template_weakmap.deref().base);
        }
        // Check that the list is in the appropriate location on the weakmap, and
        // that the appropriate entry is in the right location in this list.
        // DCHECK_EQ(Cast<EphemeronHashTable>(native_context->template_weakmap()) ->lookup(script, hash),
        //     *cached_templates);
        // DCHECK_EQ(cached_templates->get(cached_templates->ulength().value() - 1), *template_object);
        template_object
    }
}
