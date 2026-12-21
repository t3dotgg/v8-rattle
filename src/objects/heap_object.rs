// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-inl.h, src/objects/heap-object.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{ACQUIRE_LOAD, AcquireLoadTag, HeapObjectReferenceType, RELAXED_LOAD, RelaxedLoadTag};
use crate::src::common::ptr_compr::{read_maybe_unaligned_value, write_maybe_unaligned_value};
use crate::src::heap::heap_layout::AllowFrom;
use crate::src::objects::instance_type;
use crate::src::objects::casting::{CastTraitsHeapObject, CastTraitsImpl, try_cast};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::instance_type::{
    is_abstract_code_map, is_accessor_info_map, is_accessor_pair_map, is_aliased_arguments_entry_map,
    is_allocation_site_map, is_array_boilerplate_description_map, is_array_list_map, is_async_resume_task_map,
    is_atom_regexp_data_map, is_bigint_map, is_byte_array_map, is_bytecode_array_map, is_bytecode_wrapper_map,
    is_callable_js_function_map, is_callable_task_map, is_callback_task_map, is_cell_map, is_class_positions_map,
    is_closure_feedback_cell_array_map, is_code_map, is_code_wrapper_map, is_cons_string_map, is_context_cell_map,
    is_context_map_, is_cpp_gc_managed_base_map, is_cpp_heap_external_object_map, is_data_handler_map,
    is_debug_info_map, is_descriptor_array_map, is_dictionary_template_info_map, is_embedder_data_array_map,
    is_enum_cache_map, is_ephemeron_hash_table_map, is_error_stack_data_map, is_exposed_trusted_object_map,
    is_external_string_map, is_feedback_cell_map, is_feedback_metadata_map, is_feedback_vector_map, is_filler_map,
    is_fixed_array_base_map, is_fixed_array_exact_map, is_fixed_array_map, is_fixed_double_array_map, is_foreign_map,
    is_free_space_map, is_function_template_info_map, is_function_template_rare_data_map, is_global_dictionary_map,
    is_hash_table_map, is_heap_number_map_, is_hole_map, is_instruction_stream_map, is_interceptor_info_map,
    is_internalized_string_map, is_interpreter_data_map, is_ir_regexp_data_map, is_js_api_object_map,
    is_js_api_wrapper_object_map_, is_js_arguments_object_map_, is_js_array_buffer_map, is_js_array_buffer_view_map,
    is_js_array_constructor_map, is_js_array_iterator_map, is_js_array_iterator_prototype_map, is_js_array_map_,
    is_js_async_disposable_stack_map, is_js_async_function_object_map, is_js_async_generator_object_map,
    is_js_bound_function_map, is_js_collator_map, is_js_collection_map, is_js_context_extension_object_map,
    is_js_data_view_map, is_js_date_map, is_js_date_time_format_map, is_js_deferred_module_namespace_map,
    is_js_display_names_map, is_js_disposable_stack_base_map, is_js_duration_format_map, is_js_error_map_,
    is_js_external_object_map, is_js_finalization_registry_map, is_js_function_map,
    is_js_function_or_bound_function_or_wrapped_function_map, is_js_function_with_prototype_map,
    is_js_function_without_prototype_map_, is_js_generator_object_map, is_js_global_object_map_,
    is_js_global_proxy_map_, is_js_iterator_prototype_map, is_js_list_format_map, is_js_locale_map,
    is_js_map_iterator_map, is_js_map_iterator_prototype_map, is_js_map_map, is_js_message_object_map,
    is_js_module_namespace_map_, is_js_number_format_map, is_js_object_exact_map, is_js_object_map_,
    is_js_object_prototype_map, is_js_plural_rules_map, is_js_primitive_wrapper_map, is_js_promise_constructor_map,
    is_js_promise_map, is_js_promise_prototype_map, is_js_proxy_map_, is_js_rab_gsab_data_view_map, is_js_raw_json_map,
    is_js_receiver_map_, is_js_regexp_constructor_map, is_js_regexp_map, is_js_regexp_prototype_map,
    is_js_relative_time_format_map, is_js_segment_iterator_map, is_js_segmenter_map, is_js_segments_map,
    is_js_set_iterator_map, is_js_set_iterator_prototype_map, is_js_set_map, is_js_set_prototype_map,
    is_js_set_value_iterator_map, is_js_shadow_realm_map, is_js_special_object_map, is_js_string_iterator_map,
    is_js_string_iterator_prototype_map, is_js_sync_disposable_stack_map, is_js_temporal_duration_map,
    is_js_temporal_instant_map, is_js_temporal_plain_date_map, is_js_temporal_plain_date_time_map,
    is_js_temporal_plain_month_day_map, is_js_temporal_plain_time_map, is_js_temporal_plain_year_month_map,
    is_js_temporal_zoned_date_time_map, is_js_typed_array_map_, is_js_typed_array_prototype_map,
    is_js_weak_collection_map, is_js_weak_map_map, is_js_weak_ref_map, is_js_weak_set_map, is_js_wrapped_function_map,
    is_jsv8_break_iterator_map, is_load_handler_map, is_map_map, is_module_map, is_module_request_map,
    is_name_dictionary_map, is_name_map, is_name_to_index_hash_table_map, is_native_context_map,
    is_number_dictionary_map, is_object_boilerplate_description_map, is_object_template_info_map, is_oddball_map,
    is_ordered_hash_map_map, is_ordered_hash_set_map, is_ordered_name_dictionary_map, is_preparse_data_map,
    is_primitive_heap_object_map, is_promise_capability_map, is_promise_fulfill_reaction_job_task_map,
    is_promise_reaction_job_task_map, is_promise_reaction_map, is_promise_reject_reaction_job_task_map,
    is_promise_resolve_thenable_job_task_map, is_property_array_map, is_property_cell_map, is_property_dictionary_map,
    is_prototype_info_map, is_prototype_shared_closure_info_map, is_regexp_boilerplate_description_map,
    is_regexp_data_map, is_regexp_data_wrapper_map, is_scope_info_map, is_script_context_table_map, is_script_map,
    is_seq_one_byte_string_map, is_seq_string_map, is_seq_two_byte_string_map, is_shared_function_info_map,
    is_sliced_string_map, is_small_ordered_hash_map_map, is_small_ordered_hash_set_map,
    is_small_ordered_name_dictionary_map, is_source_text_module_map, is_stack_trace_info_map, is_store_handler_map,
    is_string_map_, is_symbol_map, is_synthetic_module_map, is_template_info_map, is_template_object_description_map,
    is_thin_string_map, is_transition_array_map, is_trusted_byte_array_map, is_trusted_fixed_array_map,
    is_trusted_object_map, is_tuple2_map, is_typed_array_constructor_map, is_uncompiled_data_map,
    is_uncompiled_data_with_preparse_data_and_job_map, is_uncompiled_data_with_preparse_data_map,
    is_uncompiled_data_without_preparse_data_map, is_uncompiled_data_without_preparse_data_with_job_map,
    is_uninitialized_heap_number_map, is_wasm_array_map, is_wasm_capi_function_data_map,
    is_wasm_continuation_object_map, is_wasm_custom_map_map_, is_wasm_custom_map_wrapper_map,
    is_wasm_dispatch_table_map, is_wasm_exception_package_map, is_wasm_exception_tag_map,
    is_wasm_exported_function_data_map, is_wasm_func_ref_map, is_wasm_function_data_map, is_wasm_global_object_map,
    is_wasm_import_data_map, is_wasm_instance_object_map, is_wasm_memory_object_map, is_wasm_module_object_map,
    is_wasm_object_map_, is_wasm_resume_data_map, is_wasm_string_view_iter_map, is_wasm_struct_map,
    is_wasm_suspending_object_map, is_wasm_table_object_map, is_wasm_tag_object_map, is_wasm_trusted_instance_data_map,
    is_wasm_type_info_map, is_wasm_value_object_map, is_weak_array_list_map, is_weak_cell_map, is_weak_fixed_array_map,
    is_weak_homomorphic_fixed_array_map,
};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::object_predicates::{is_heap_object, is_smi, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionSwissNameDictionary};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn eq(obj: Ptr<HeapObject>, ptr: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> bool {
    TaggedHeapObject::from_heap_object(obj).base.eq(ptr)
}

#[inline]
pub unsafe fn eq_tagged_impl(
    ptr: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    obj: Ptr<HeapObject>,
) -> bool {
    ptr.eq(TaggedHeapObject::from_heap_object(obj).base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationWitness {
    pub object: TaggedHeapObject,
    pub roots: ReadOnlyRoots,
    pub write_barrier_mode: WriteBarrierMode,
}

impl AllocationWitness {
    #[inline]
    pub unsafe fn object(&self) -> Ptr<HeapObject> { self.object.deref() }

    #[inline]
    pub unsafe fn roots(&self) -> ReadOnlyRoots { self.roots }

    #[inline]
    pub unsafe fn write_barrier_mode(&self) -> WriteBarrierMode { self.write_barrier_mode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObject {
    pub map: TaggedMember<Map>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VerificationMode {
    SafeMapTransition,
    PotentialLayoutChange,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmitWriteBarrier {
    Yes,
    No,
}

impl HeapObject {
    /// Converts an address to a HeapObject pointer.
    #[inline]
    // DCHECK_TAG_ALIGNED(address);
    pub unsafe fn from_address(address: usize) -> TaggedHeapObject {
        TaggedHeapObject::with_ptr(address.wrapping_add(HEAP_OBJECT_TAG as usize))
    }

    /// Returns the address of this HeapObject.
    #[inline]
    pub unsafe fn address(&self) -> usize { self.p().raw() as usize }

    /// Compatibility with old code expecting HeapObject to be a tagged wrapper.
    /// TODO(leszeks): Remove this.
    #[inline]
    pub unsafe fn ptr(&self) -> usize { self.address().wrapping_add(HEAP_OBJECT_TAG as usize) }

    pub unsafe fn size_from_map_raw(p0: *const Self, p1: Tagged<Map>) -> i32 { (*p0).size_from_map(p1) }

    #[inline]
    pub unsafe fn read_field<T: Copy>(&self, offset: usize) -> T {
        read_maybe_unaligned_value(self.field_address(offset))
    }

    #[inline]
    pub unsafe fn write_field<T: Copy>(&self, offset: usize, value: T) {
        write_maybe_unaligned_value(self.field_address(offset), value);
    }

    /// Static overwrites of TaggedImpl's IsSmi/IsHeapObject, to avoid conflicts
    /// with is_smi(Tagged<HeapObject>) inside HeapObject subclasses' methods.
    pub unsafe fn is_smi<T: Copy>(obj: TaggedUnion<T, TaggedObject>) -> bool { is_smi_object(obj.base) }

    #[inline]
    pub unsafe fn field_address(&self, offset: usize) -> usize { self.address().wrapping_add(offset) }
}

impl EmitWriteBarrier {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Yes as i32 || number > Self::No as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HeapObject {
    #[inline]
    pub unsafe fn operator_new(size: usize, witness: Ptr<AllocationWitness>) -> Ptr<rt::c_void> {
        witness.object().cast()
    }
}

const _: () = assert!(offset_of!(HeapObject, map) == Internals::HEAP_OBJECT_MAP_OFFSET as usize);

impl HeapObject {
    pub unsafe fn is_smi_object(obj: TaggedObject) -> bool { is_smi_object(obj) }

    pub unsafe fn is_smi_maybe_object(
        obj: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> bool {
        is_smi(obj.base)
    }

    pub unsafe fn is_heap_object_object(obj: TaggedObject) -> bool { is_heap_object(obj) }

    pub unsafe fn is_heap_object_smi(obj: TaggedUnionSwissNameDictionary) -> bool { is_heap_object(obj.base) }
}

impl TaggedHeapObject {
    /// Define Tagged<HeapObject> now that HeapObject exists.
    #[inline(always)]
    pub unsafe fn deref(self) -> Ptr<HeapObject> { self.to_raw_ptr() }

    #[inline(always)]
    pub unsafe fn arrow(self) -> Ptr<HeapObject> { self.to_raw_ptr() }

    #[inline(always)]
    pub unsafe fn to_raw_ptr(self) -> Ptr<HeapObject> { Ptr::new(self.address() as *mut HeapObject) }
}

impl HeapObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// During garbage collection, the map word of a heap object does not
    /// necessarily contain a map pointer.
    #[inline]
    pub unsafe fn map_word(&self, tag: RelaxedLoadTag) -> MapWord {
        <TaggedField<MapWord>>::relaxed_load_map_word(TaggedHeapObject::from_heap_object(self.p()))
    }

    /// Access the map word using acquire load and release store.
    #[inline]
    pub unsafe fn map_word_acquire_load_tag(&self, tag: AcquireLoadTag) -> MapWord {
        <TaggedField<MapWord>>::acquire_load_no_unpack(TaggedHeapObject::from_heap_object(self.p()), 0)
    }

    /// [map]: Contains a map which contains the object's reflective
    /// information.
    #[inline]
    pub unsafe fn map(&self) -> Tagged<Map> { self.map_word(RELAXED_LOAD).to_map() }

    /// Access the map using acquire load and release store.
    #[inline]
    pub unsafe fn map_with_tag(&self, tag: AcquireLoadTag) -> Tagged<Map> {
        self.map_word_acquire_load_tag(ACQUIRE_LOAD).to_map()
    }

    /// Returns the heap object's size in bytes
    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size_from_map(self.map()) }

    #[inline]
    pub unsafe fn safe_size(&self) -> SafeHeapObjectSize { self.safe_size_from_map(self.map()) }
}

#[inline(always)]
pub unsafe fn is_abstract_code(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_abstract_code_map(map_object)
}

#[inline(always)]
pub unsafe fn is_accessor_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_accessor_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_accessor_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_accessor_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_accessor_pair(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_accessor_pair_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_accessor_pair_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_accessor_pair_map(map_object)
}

#[inline(always)]
pub unsafe fn is_aliased_arguments_entry(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_aliased_arguments_entry_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_aliased_arguments_entry_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_aliased_arguments_entry_map(map_object)
}

#[inline(always)]
pub unsafe fn is_allocation_site(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_allocation_site_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_allocation_site_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_allocation_site_map(map_object)
}

#[inline(always)]
pub unsafe fn is_array_boilerplate_description(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_array_boilerplate_description_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_array_boilerplate_description_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_array_boilerplate_description_map(map_object)
}

#[inline(always)]
pub unsafe fn is_array_list(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_array_list_map(map_object)
}

#[inline(always)]
pub unsafe fn is_async_resume_task(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_async_resume_task_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_async_resume_task_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_async_resume_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_atom_regexp_data(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_atom_regexp_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_bigint(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_bigint_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_bigint_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_bigint_map(map_object)
}

#[inline(always)]
pub unsafe fn is_byte_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_byte_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_byte_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_byte_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_bytecode_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_bytecode_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_bytecode_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_bytecode_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_bytecode_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_bytecode_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_bytecode_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_bytecode_wrapper_map(map_object)
}

#[inline(always)]
pub unsafe fn is_callable_js_function(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_callable_js_function_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_callable_js_function_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_callable_js_function_map(map_object)
}

#[inline(always)]
pub unsafe fn is_callable_task(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_callable_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_callback_task(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_callback_task_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_callback_task_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_callback_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_cell(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_cell_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_cell_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_cell_map(map_object)
}

#[inline(always)]
pub unsafe fn is_class_positions(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_class_positions_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_class_positions_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_class_positions_map(map_object)
}

#[inline(always)]
pub unsafe fn is_closure_feedback_cell_array(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_closure_feedback_cell_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_code(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_code_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_code_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_code_map(map_object)
}

#[inline(always)]
pub unsafe fn is_code_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_code_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_code_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_code_wrapper_map(map_object)
}

#[inline(always)]
pub unsafe fn is_cons_string(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_cons_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_context(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_context_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_context_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_context_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_context_cell(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_context_cell_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_context_cell_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_context_cell_map(map_object)
}

#[inline(always)]
pub unsafe fn is_cpp_gc_managed_base(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_cpp_gc_managed_base_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_cpp_gc_managed_base_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_cpp_gc_managed_base_map(map_object)
}

#[inline(always)]
pub unsafe fn is_cpp_heap_external_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_cpp_heap_external_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_cpp_heap_external_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_cpp_heap_external_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_data_handler(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_data_handler_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_data_handler_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_data_handler_map(map_object)
}

#[inline(always)]
pub unsafe fn is_debug_info(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_debug_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_descriptor_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_descriptor_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_descriptor_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_descriptor_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_dictionary_template_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_dictionary_template_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_dictionary_template_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_dictionary_template_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_embedder_data_array(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_embedder_data_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_enum_cache(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_enum_cache_map(map_object)
}

#[inline(always)]
pub unsafe fn is_ephemeron_hash_table(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_ephemeron_hash_table_map(map_object)
}

#[inline(always)]
pub unsafe fn is_error_stack_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_error_stack_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_error_stack_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_error_stack_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_exposed_trusted_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_exposed_trusted_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_external_one_byte_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_external_one_byte_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_external_one_byte_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    instance_type::is_external_one_byte_string(map_object)
}

#[inline(always)]
pub unsafe fn is_external_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_external_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_external_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_external_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_external_two_byte_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_external_two_byte_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_external_two_byte_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    instance_type::is_external_two_byte_string(map_object)
}

#[inline(always)]
pub unsafe fn is_feedback_cell(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_feedback_cell_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_feedback_cell_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_feedback_cell_map(map_object)
}

#[inline(always)]
pub unsafe fn is_feedback_metadata(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_feedback_metadata_map(map_object)
}

#[inline(always)]
pub unsafe fn is_feedback_vector(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_feedback_vector_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_feedback_vector_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_feedback_vector_map(map_object)
}

#[inline(always)]
pub unsafe fn is_filler(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_filler_map(map_object)
}

#[inline(always)]
pub unsafe fn is_fixed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_fixed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_fixed_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_fixed_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_fixed_array_base(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_fixed_array_base_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_fixed_array_base_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_fixed_array_base_map(map_object)
}

#[inline(always)]
pub unsafe fn is_fixed_array_exact(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_fixed_array_exact_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_fixed_array_exact_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_fixed_array_exact_map(map_object)
}

#[inline(always)]
pub unsafe fn is_fixed_double_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_fixed_double_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_fixed_double_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_fixed_double_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_foreign(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_foreign_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_foreign_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_foreign_map(map_object)
}

#[inline(always)]
pub unsafe fn is_free_space(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_free_space_map(map_object)
}

#[inline(always)]
pub unsafe fn is_free_space_or_filler(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    instance_type::is_free_space_or_filler(map_object)
}

#[inline(always)]
pub unsafe fn is_function_template_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_function_template_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_function_template_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_function_template_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_function_template_rare_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_function_template_rare_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_function_template_rare_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_function_template_rare_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_global_dictionary(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_global_dictionary_map(map_object)
}

#[inline(always)]
pub unsafe fn is_hash_table(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_hash_table_map(map_object)
}

#[inline(always)]
pub unsafe fn is_heap_number(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_heap_number_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_heap_number_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_heap_number_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_hole(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_hole_map(map_object)
}

#[inline(always)]
pub unsafe fn is_instruction_stream(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_instruction_stream_map(map_object)
}

#[inline(always)]
pub unsafe fn is_interceptor_info(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_interceptor_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_internalized_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_internalized_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_internalized_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_internalized_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_interpreter_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_interpreter_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_interpreter_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_interpreter_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_ir_regexp_data(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_ir_regexp_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_api_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_api_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_api_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_api_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_api_wrapper_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_api_wrapper_object_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_arguments_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_arguments_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_arguments_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_arguments_object_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_array_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_array_buffer(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_array_buffer_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_array_buffer_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_array_buffer_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_array_buffer_view(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_array_buffer_view_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_array_buffer_view_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_array_buffer_view_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_array_constructor(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_array_constructor_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_array_iterator(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_array_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_array_iterator_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_array_iterator_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_async_disposable_stack(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_async_disposable_stack_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_async_disposable_stack_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_async_disposable_stack_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_async_function_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_async_function_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_async_generator_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_async_generator_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_bound_function(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_bound_function_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_bound_function_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_bound_function_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_collator(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_collator_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_collator_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_collator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_collection(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_collection_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_context_extension_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_context_extension_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_context_extension_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_context_extension_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_data_view(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_data_view_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_data_view_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_data_view_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_date(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_date_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_date_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_date_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_date_time_format(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_date_time_format_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_date_time_format_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_date_time_format_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_deferred_module_namespace(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_deferred_module_namespace_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_deferred_module_namespace_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_deferred_module_namespace_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_display_names(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_display_names_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_display_names_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_display_names_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_disposable_stack_base(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_disposable_stack_base_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_duration_format(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_duration_format_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_duration_format_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_duration_format_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_error(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_error_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_error_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_error_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_external_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_external_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_external_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_external_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_finalization_registry(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_finalization_registry_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_finalization_registry_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_finalization_registry_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_function(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_function_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_function_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_function_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_function_or_bound_function_or_wrapped_function(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_function_or_bound_function_or_wrapped_function_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_function_or_bound_function_or_wrapped_function_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_function_or_bound_function_or_wrapped_function_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_function_with_prototype(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_function_with_prototype_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_function_with_prototype_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_function_with_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_function_without_prototype(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_function_without_prototype_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_function_without_prototype_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_function_without_prototype_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_generator_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_generator_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_generator_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_generator_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_global_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_global_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_global_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_global_object_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_global_proxy(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_global_proxy_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_global_proxy_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_global_proxy_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_iterator_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_iterator_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_list_format(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_list_format_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_list_format_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_list_format_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_locale(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_locale_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_locale_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_locale_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_map(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_map_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_map_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_map_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_map_iterator(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_map_iterator_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_map_iterator_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_map_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_map_iterator_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_map_iterator_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_message_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_message_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_message_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_message_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_module_namespace(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_module_namespace_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_module_namespace_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_module_namespace_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_number_format(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_number_format_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_number_format_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_number_format_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_object_map_(map_object)
}

#[inline]
pub unsafe fn is_js_object_exact(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_object_exact_heap_object(ho)
}

#[inline]
pub unsafe fn is_js_object_exact_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_object_exact_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_object_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_object_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_plural_rules(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_plural_rules_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_plural_rules_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_plural_rules_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_primitive_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_primitive_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_primitive_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_primitive_wrapper_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_promise(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_promise_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_promise_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_promise_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_promise_constructor(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_promise_constructor_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_promise_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_promise_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_proxy(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_proxy_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_proxy_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_proxy_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_rab_gsab_data_view(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_rab_gsab_data_view_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_rab_gsab_data_view_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_rab_gsab_data_view_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_raw_json(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_raw_json_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_raw_json_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_raw_json_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_receiver(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_receiver_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_receiver_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_receiver_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_regexp(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_regexp_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_regexp_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_regexp_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_regexp_constructor(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_regexp_constructor_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_regexp_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_regexp_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_relative_time_format(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_relative_time_format_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_relative_time_format_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_relative_time_format_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_segment_iterator(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_segment_iterator_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_segment_iterator_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_segment_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_segmenter(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_segmenter_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_segmenter_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_segmenter_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_segments(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_segments_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_segments_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_segments_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_set(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_set_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_set_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_set_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_set_iterator(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_set_iterator_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_set_iterator_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_set_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_set_iterator_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_set_iterator_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_set_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_set_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_set_value_iterator(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_set_value_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_shadow_realm(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_shadow_realm_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_shadow_realm_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_shadow_realm_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_special_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_special_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_string_iterator(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_string_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_string_iterator_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_string_iterator_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_sync_disposable_stack(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_sync_disposable_stack_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_sync_disposable_stack_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_sync_disposable_stack_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_duration(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_duration_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_duration_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_duration_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_instant(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_instant_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_instant_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_instant_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_plain_date_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_plain_date_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date_time(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_plain_date_time_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_date_time_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_plain_date_time_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_month_day(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_plain_month_day_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_month_day_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_plain_month_day_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_time(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_plain_time_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_time_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_plain_time_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_year_month(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_plain_year_month_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_plain_year_month_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_plain_year_month_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_temporal_zoned_date_time(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_temporal_zoned_date_time_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_temporal_zoned_date_time_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_temporal_zoned_date_time_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_typed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_typed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_typed_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_typed_array_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_js_typed_array_prototype(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_typed_array_prototype_map(map_object)
}

#[inline(always)]
pub unsafe fn is_jsv8_break_iterator(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_jsv8_break_iterator_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_jsv8_break_iterator_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_jsv8_break_iterator_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_weak_collection(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_weak_collection_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_weak_collection_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_weak_collection_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_weak_map(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_weak_map_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_weak_map_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_weak_map_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_weak_ref(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_weak_ref_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_weak_ref_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_weak_ref_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_weak_set(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_weak_set_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_weak_set_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_weak_set_map(map_object)
}

#[inline(always)]
pub unsafe fn is_js_wrapped_function(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_js_wrapped_function_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_js_wrapped_function_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_js_wrapped_function_map(map_object)
}

#[inline(always)]
pub unsafe fn is_load_handler(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_load_handler_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_load_handler_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_load_handler_map(map_object)
}

#[inline(always)]
pub unsafe fn is_map(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_map_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_map_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_map_map(map_object)
}

#[inline(always)]
pub unsafe fn is_module(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_module_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_module_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_module_map(map_object)
}

#[inline(always)]
pub unsafe fn is_module_request(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_module_request_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_module_request_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_module_request_map(map_object)
}

#[inline(always)]
pub unsafe fn is_name(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_name_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_name_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_name_map(map_object)
}

#[inline(always)]
pub unsafe fn is_name_dictionary(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_name_dictionary_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_name_dictionary_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_name_dictionary_map(map_object)
}

#[inline(always)]
pub unsafe fn is_name_to_index_hash_table(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_name_to_index_hash_table_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_name_to_index_hash_table_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_name_to_index_hash_table_map(map_object)
}

#[inline(always)]
pub unsafe fn is_native_context(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_native_context_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_native_context_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_native_context_map(map_object)
}

#[inline(always)]
pub unsafe fn is_number_dictionary(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_number_dictionary_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_number_dictionary_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_number_dictionary_map(map_object)
}

#[inline(always)]
pub unsafe fn is_object_boilerplate_description(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_object_boilerplate_description_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_object_boilerplate_description_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_object_boilerplate_description_map(map_object)
}

#[inline(always)]
pub unsafe fn is_object_template_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_object_template_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_object_template_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_object_template_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_oddball(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_oddball_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_oddball_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_oddball_map(map_object)
}

#[inline(always)]
pub unsafe fn is_ordered_hash_map(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_ordered_hash_map_map(map_object)
}

#[inline(always)]
pub unsafe fn is_ordered_hash_set(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_ordered_hash_set_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_ordered_hash_set_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_ordered_hash_set_map(map_object)
}

#[inline(always)]
pub unsafe fn is_ordered_name_dictionary(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_ordered_name_dictionary_map(map_object)
}

#[inline(always)]
pub unsafe fn is_preparse_data(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_preparse_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_primitive_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_primitive_heap_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_promise_capability(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_promise_capability_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_promise_capability_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_promise_capability_map(map_object)
}

#[inline(always)]
pub unsafe fn is_promise_fulfill_reaction_job_task(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_promise_fulfill_reaction_job_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_promise_reaction(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_promise_reaction_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_promise_reaction_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_promise_reaction_map(map_object)
}

#[inline(always)]
pub unsafe fn is_promise_reaction_job_task(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_promise_reaction_job_task_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_promise_reaction_job_task_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_promise_reaction_job_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_promise_reject_reaction_job_task(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_promise_reject_reaction_job_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_promise_resolve_thenable_job_task(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_promise_resolve_thenable_job_task_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_promise_resolve_thenable_job_task_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_promise_resolve_thenable_job_task_map(map_object)
}

#[inline(always)]
pub unsafe fn is_property_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_property_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_property_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_property_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_property_cell(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_property_cell_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_property_cell_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_property_cell_map(map_object)
}

#[inline(always)]
pub unsafe fn is_property_dictionary(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_property_dictionary_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_property_dictionary_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_property_dictionary_map(map_object)
}

#[inline(always)]
pub unsafe fn is_prototype_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_prototype_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_prototype_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_prototype_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_prototype_shared_closure_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_prototype_shared_closure_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_prototype_shared_closure_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_prototype_shared_closure_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_regexp_boilerplate_description(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_regexp_boilerplate_description_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_regexp_boilerplate_description_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_regexp_boilerplate_description_map(map_object)
}

#[inline(always)]
pub unsafe fn is_regexp_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_regexp_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_regexp_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_regexp_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_regexp_data_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_regexp_data_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_regexp_data_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_regexp_data_wrapper_map(map_object)
}

#[inline(always)]
pub unsafe fn is_scope_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_scope_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_scope_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_scope_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_script(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_script_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_script_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_script_map(map_object)
}

#[inline(always)]
pub unsafe fn is_script_context_table(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_script_context_table_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_script_context_table_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_script_context_table_map(map_object)
}

#[inline(always)]
pub unsafe fn is_seq_one_byte_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_seq_one_byte_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_seq_one_byte_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_seq_one_byte_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_seq_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_seq_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_seq_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_seq_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_seq_two_byte_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_seq_two_byte_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_seq_two_byte_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_seq_two_byte_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_shared_function_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_shared_function_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_shared_function_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_shared_function_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_sliced_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_sliced_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_sliced_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_sliced_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_map(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_small_ordered_hash_map_map(map_object)
}

#[inline(always)]
pub unsafe fn is_small_ordered_hash_set(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_small_ordered_hash_set_map(map_object)
}

#[inline(always)]
pub unsafe fn is_small_ordered_name_dictionary(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_small_ordered_name_dictionary_map(map_object)
}

#[inline(always)]
pub unsafe fn is_source_text_module(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_source_text_module_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_source_text_module_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_source_text_module_map(map_object)
}

#[inline(always)]
pub unsafe fn is_stack_trace_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_stack_trace_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_stack_trace_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_stack_trace_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_store_handler(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_store_handler_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_store_handler_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_store_handler_map(map_object)
}

#[inline(always)]
pub unsafe fn is_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_string_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_symbol(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_symbol_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_symbol_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_symbol_map(map_object)
}

#[inline(always)]
pub unsafe fn is_synthetic_module(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_synthetic_module_map(map_object)
}

#[inline(always)]
pub unsafe fn is_template_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_template_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_template_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_template_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_template_object_description(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_template_object_description_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_template_object_description_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_template_object_description_map(map_object)
}

#[inline(always)]
pub unsafe fn is_thin_string(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_thin_string_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_thin_string_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_thin_string_map(map_object)
}

#[inline]
pub unsafe fn is_thin_string_heap_object_with_acquire_load_tag(obj: TaggedHeapObject, p2: AcquireLoadTag) -> bool {
    let map_object = obj.map_with_tag(ACQUIRE_LOAD);
    is_thin_string_map(map_object)
}

#[inline(always)]
pub unsafe fn is_transition_array(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_transition_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_trusted_byte_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_trusted_byte_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_trusted_byte_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_trusted_byte_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_trusted_fixed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_trusted_fixed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_trusted_fixed_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_trusted_fixed_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_trusted_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_trusted_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_trusted_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_trusted_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_tuple2(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_tuple2_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_tuple2_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_tuple2_map(map_object)
}

#[inline(always)]
pub unsafe fn is_typed_array_constructor(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_typed_array_constructor_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_uncompiled_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_uncompiled_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_uncompiled_data_with_preparse_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_uncompiled_data_with_preparse_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_with_preparse_data_and_job(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_uncompiled_data_with_preparse_data_and_job_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_uncompiled_data_without_preparse_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_uncompiled_data_without_preparse_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uncompiled_data_without_preparse_data_with_job(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_uncompiled_data_without_preparse_data_with_job_map(map_object)
}

#[inline(always)]
pub unsafe fn is_uninitialized_heap_number(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_uninitialized_heap_number_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_uninitialized_heap_number_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_uninitialized_heap_number_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_capi_function_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_capi_function_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_capi_function_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_capi_function_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_continuation_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_continuation_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_continuation_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_continuation_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_custom_map_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_custom_map_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_custom_map_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_custom_map_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_custom_map_wrapper_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_dispatch_table(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_dispatch_table_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_exception_package(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_exception_package_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_exception_package_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_exception_package_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_exception_tag(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_exception_tag_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_exception_tag_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_exception_tag_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_exported_function_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_exported_function_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_exported_function_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_exported_function_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_func_ref(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_func_ref_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_func_ref_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_func_ref_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_function_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_function_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_function_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_function_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_global_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_global_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_global_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_global_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_import_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_import_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_import_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_import_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_instance_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_instance_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_instance_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_instance_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_memory_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_memory_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_memory_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_memory_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_module_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_module_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_module_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_module_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_object_map_(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_resume_data(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_resume_data_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_resume_data_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_resume_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_string_view_iter(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_string_view_iter_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_string_view_iter_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_string_view_iter_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_struct(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_struct_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_struct_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_struct_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_suspending_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_suspending_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_suspending_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_suspending_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_table_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_table_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_table_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_table_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_tag_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_tag_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_tag_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_tag_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_trusted_instance_data(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_trusted_instance_data_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_type_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_type_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_type_info_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_type_info_map(map_object)
}

#[inline(always)]
pub unsafe fn is_wasm_value_object(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_wasm_value_object_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_value_object_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_wasm_value_object_map(map_object)
}

#[inline(always)]
pub unsafe fn is_weak_array_list(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_weak_array_list_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_weak_array_list_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_weak_array_list_map(map_object)
}

#[inline(always)]
pub unsafe fn is_weak_cell(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_weak_cell_map(map_object)
}

#[inline(always)]
pub unsafe fn is_weak_fixed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_weak_fixed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_weak_fixed_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_weak_fixed_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_weak_homomorphic_fixed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_weak_homomorphic_fixed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_weak_homomorphic_fixed_array_heap_object(obj: TaggedHeapObject) -> bool {
    let map_object = obj.map();
    is_weak_homomorphic_fixed_array_map(map_object)
}

#[inline(always)]
pub unsafe fn is_dependent_code(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<
        HeapObject,
        Object,
        _,
        _,
        CastTraitsImpl<HeapObject>,
        CastTraitsHeapObject,
        (),
        _,
        CastTraitsHeapObject,
        (),
        _,
        _,
        _,
        _,
    >(obj, ho.p())
        && is_dependent_code_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_dependent_code_heap_object(obj: TaggedHeapObject) -> bool { is_weak_array_list_heap_object(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsByteArray {
    pub _empty: u8,
}

rt::forward!(CastTraitsByteArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsByteArray as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsByteArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_byte_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_byte_array_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsExternalOneByteString {
    pub _empty: u8,
}

rt::forward!(CastTraitsExternalOneByteString as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsExternalOneByteString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_external_one_byte_string_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsExternalString {
    pub _empty: u8,
}

rt::forward!(CastTraitsExternalString as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsExternalString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_external_string_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsFixedArray {
    pub _empty: u8,
}

rt::forward!(CastTraitsFixedArray as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsFixedArray as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsFixedArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_fixed_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_fixed_array_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsFreeSpace {
    pub _empty: u8,
}

rt::forward!(CastTraitsFreeSpace as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsFreeSpace {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_free_space(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsHeapNumber {
    pub _empty: u8,
}

rt::forward!(CastTraitsHeapNumber as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsHeapNumber as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsHeapNumber {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_heap_number(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_heap_number_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInternalizedString {
    pub _empty: u8,
}

rt::forward!(CastTraitsInternalizedString as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsInternalizedString as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsInternalizedString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_internalized_string(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_internalized_string_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSProxy {
    pub _empty: u8,
}

rt::forward!(CastTraitsJSProxy as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsJSProxy {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_proxy_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsMap {
    pub _empty: u8,
}

rt::forward!(CastTraitsMap as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsMap as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsMap {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_map(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_map_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsName {
    pub _empty: u8,
}

rt::forward!(CastTraitsName as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsName {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_name_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsScopeInfo {
    pub _empty: u8,
}

rt::forward!(CastTraitsScopeInfo as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsScopeInfo as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsScopeInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_scope_info(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_scope_info_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSeqOneByteString {
    pub _empty: u8,
}

rt::forward!(CastTraitsSeqOneByteString as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsSeqOneByteString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_seq_one_byte_string_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSlicedString {
    pub _empty: u8,
}

rt::forward!(CastTraitsSlicedString as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);

impl CastTraitsSlicedString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_sliced_string(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsString {
    pub _empty: u8,
}

rt::forward!(CastTraitsString as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsString as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_string(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_string_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSymbol {
    pub _empty: u8,
}

rt::forward!(CastTraitsSymbol as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsSymbol as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsSymbol {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_symbol(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_symbol_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsThinString {
    pub _empty: u8,
}

rt::forward!(CastTraitsThinString as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsThinString {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_thin_string_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsAccessorPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsArrayBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsPrototypeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsPrototypeSharedClosureInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsRegExpDataWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTuple2 {
    pub _empty: u8,
}

rt::forward!(CastTraitsAccessorPair as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsArrayBoilerplateDescription as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsPrototypeInfo as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsPrototypeSharedClosureInfo as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsRegExpDataWrapper as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsScript as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsScript as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsTuple2 as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsTuple2 as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsAccessorPair {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_accessor_pair(value) }
}

impl CastTraitsArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_array_boilerplate_description_heap_object(value) }
}

impl CastTraitsPrototypeInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_prototype_info(value) }
}

impl CastTraitsPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_prototype_shared_closure_info(value) }
}

impl CastTraitsRegExpDataWrapper {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_regexp_data_wrapper_heap_object(value) }
}

impl CastTraitsScript {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_script(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_script_heap_object(value) }
}

impl CastTraitsTuple2 {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_tuple2(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_tuple2_heap_object(value) }
}

#[inline]
pub unsafe fn is_js_error_heap_object_ptr(obj: Ptr<HeapObject>) -> bool {
    is_js_error_heap_object(TaggedHeapObject::from_heap_object(obj))
}

pub const TAG: usize = 1;

/// The part of an address that all objects of the cage share.
pub const CAGE: usize = !0xffff_ffff;

// Offsets of fields.
pub const TYPE_AND_BITS: usize = core::mem::offset_of!(Map, instance_type);

pub const BIT_FIELD_3: usize = core::mem::offset_of!(Map, bit_field3);

pub const PROTOTYPE: usize = core::mem::offset_of!(Map, prototype);

pub const DESCRIPTORS: usize = core::mem::offset_of!(Map, instance_descriptors);

pub const ENTRIES: usize = core::mem::offset_of!(DescriptorArray, flexible_array_member_data);

pub const PROPERTIES: usize = core::mem::offset_of!(JSReceiver, properties_or_hash);

pub const ELEMENTS: usize = core::mem::offset_of!(JSObject, elements);

pub const LENGTH: usize = core::mem::offset_of!(FixedArrayBase, length);

/// The first element of an array.
pub const FIRST: usize = size_of::<FixedArrayBase>();

// Of Map::Bits3, and the kind of elements above the two other bits of Map::Bits2.
pub const DESCRIPTORS_SHIFT: u32 = 10;

pub const DESCRIPTORS_MASK: u32 = 1023;

pub const IS_DICTIONARY_MAP: u32 = 1 << 21;

pub const KIND_SHIFT: u32 = 26;

const CHECKED: () =
    assert!(size_of::<HeapObject>() == 4 && core::mem::offset_of!(Map, bit_field2) == TYPE_AND_BITS + 3);

/// The 4 bytes at an offset of an object.
#[inline(always)]
pub unsafe fn word(object: usize, offset: usize) -> u32 {
    *(object.wrapping_add(offset).wrapping_sub(TAG) as *const u32)
}

/// The object that a field names.
#[inline(always)]
pub unsafe fn object_at(object: usize, offset: usize) -> usize {
    (object & CAGE).wrapping_add(word(object, offset) as usize)
}

/// The instance type of an object. A `word` there also has the first two fields of bits of its map.
#[inline(always)]
pub unsafe fn type_of(object: usize) -> u32 {
    *(object_at(object, 0).wrapping_add(TYPE_AND_BITS - TAG) as *const u16) as u32
}

/// The object of a handle, whatever its type is.
#[inline(always)]
pub unsafe fn object_of<Handle: Copy>(handle: Handle) -> usize { *rt::bit_cast::<Handle, *const usize>(handle) }
