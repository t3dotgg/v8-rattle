// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-deserializer.cc, src/snapshot/read-only-deserializer.h

use crate::include::v8_internal::{
    ACCESSOR_INFO_GETTER_TAG, ACCESSOR_INFO_SETTER_TAG, API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG, API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG,
    API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG, API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG, API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG,
    API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG, API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG, API_NAMED_PROPERTY_DELETER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG, API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG,
    API_NAMED_PROPERTY_GETTER_CALLBACK_TAG, API_NAMED_PROPERTY_QUERY_CALLBACK_TAG,
    API_NAMED_PROPERTY_SETTER_CALLBACK_TAG, CppHeapPointerTagRange, ExternalPointerTag, HEAP_OBJECT_TAG, NULL_ADDRESS,
};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_eq_3, check_eq_4, check_le, cmp_le_impl_i32_lhs, fatal, unreachable, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::logging::cmp_eq_impl_u8_bytecode;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{HandleScope, direct_handle_tagged};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::heap::read_only_spaces::{
    ExternalPointerRegistryEntry, ReadOnlyArtifacts, ReadOnlyPage, ReadOnlySpace, TrustedPointerRegistryEntry,
};
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::heap_object::{HeapObject, is_exposed_trusted_object};
use crate::src::objects::instance_type::{
    InstanceType, is_accessor_info, is_code, is_function_template_info, is_interceptor_info, is_js_external_object,
    is_string,
};
use crate::src::objects::js_objects::{EXTERNAL_OBJECT_VALUE_TAG_RANGE, JSExternalObject};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball_predicates::is_inaccessible;
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::segmented_table::UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, trusted_pointer_tag_from_instance_type};
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::read_only_serializer_deserializer::{BitSet, Bytecode, EncodedExternalReference, EncodedTagged};
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::print_f;
use rt::offset_of;

/// Deserializes the read-only blob and creates the read-only roots table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyDeserializer {
    pub base: Deserializer<Isolate>,
}

impl ReadOnlyDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Deserializer::<Isolate>::destroy(this as *mut Deserializer<Isolate>); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyDeserializerVtable {
    pub destroy: unsafe fn(*mut ReadOnlyDeserializer),
    pub delete: unsafe fn(*mut ReadOnlyDeserializer),
    pub visit_root_pointers: unsafe fn(*mut ReadOnlyDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ReadOnlyDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ReadOnlyDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ReadOnlyDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut ReadOnlyDeserializer, u32),
    pub collector: unsafe fn(*const ReadOnlyDeserializer) -> i32,
}

impl rt::Destroy for ReadOnlyDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlyDeserializer) { ReadOnlyDeserializer::destroy(this) }
}

pub static READ_ONLY_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<ReadOnlyDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReadOnlyDeserializerVtable {
            destroy: ReadOnlyDeserializer::destroy,
            delete: |p0| unsafe {
                ReadOnlyDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::visit_root_pointers::<V8FileLogger>(
                    p0 as *mut Deserializer<Isolate>,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::synchronize(p0 as *mut Deserializer<Isolate>, SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageDeserializer {
    pub source: *mut SnapshotByteSource,
    pub isolate: *mut Isolate,
}

impl ReadOnlyHeapImageDeserializer {
    #[inline]
    pub unsafe fn deserialize(isolate: *mut Isolate, source: *mut SnapshotByteSource) {
        Self::deserialize_impl(&mut Self::new(isolate, source));
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, source: *mut SnapshotByteSource) -> Self { Self { source, isolate } }

    #[inline]
    pub unsafe fn deserialize_impl(this: *mut Self) {
        loop {
            let bytecode_as_int = SnapshotByteSource::get((*this).source) as i32;
            match Bytecode::from_raw(bytecode_as_int as u32) {
                Bytecode::AllocatePage => {
                    Self::allocate_page(this, false);
                }
                Bytecode::AllocatePageAt => {
                    Self::allocate_page(this, true);
                }
                Bytecode::Segment => {
                    Self::deserialize_segment(this);
                }
                Bytecode::RelocateSegment => {
                    // Handled together with Segment.
                    unreachable!();
                }
                Bytecode::ReadOnlyRootsTable => {
                    Self::deserialize_read_only_roots_table(this);
                }
                Bytecode::FinalizeReadOnlySpace => {
                    ReadOnlySpace::finalize_space_for_deserialization(
                        (*this).ro_space(),
                        SnapshotByteSource::get_uint30((*this).source) as i32,
                    );
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn allocate_page(this: *mut Self, fixed_offset: bool) {
        check_eq_4!(true, fixed_offset, c"true == fixed_offset");
        let expected_page_index = SnapshotByteSource::get_uint30((*this).source) as usize;
        let area_size_in_bytes = SnapshotByteSource::get_uint30((*this).source) as usize;
        let actual_page_index: usize = if fixed_offset {
            let compressed_page_addr = SnapshotByteSource::get_uint32((*this).source);
            let pos = Isolate::cage_base((*this).isolate).wrapping_add(compressed_page_addr as usize);
            ReadOnlySpace::allocate_next_page_at((*this).ro_space(), pos)
        } else {
            ReadOnlySpace::allocate_next_page((*this).ro_space())
        };
        check_eq_3!(actual_page_index, expected_page_index, c"actual_page_index == expected_page_index");
        ReadOnlySpace::initialize_page_for_deserialization(
            (*this).ro_space(),
            (*this).page_at(actual_page_index),
            area_size_in_bytes,
        );
    }

    #[inline]
    pub unsafe fn deserialize_segment(this: *mut Self) {
        let page_index = SnapshotByteSource::get_uint30((*this).source);
        let page = (*this).page_at(page_index as usize);
        // Copy over raw contents.
        let start = BasePage::area_start(page as *const BasePage)
            .wrapping_add(SnapshotByteSource::get_uint30((*this).source) as usize);
        let size_in_bytes = SnapshotByteSource::get_uint30((*this).source) as i32;
        check_le!(
            start.wrapping_add(size_in_bytes as usize),
            BasePage::area_end(page as *const BasePage),
            c"start + size_in_bytes <= page->area_end()"
        );
        SnapshotByteSource::copy_raw((*this).source, start as *mut rt::c_void, size_in_bytes as usize);
        if !true {
            let relocate_marker_bytecode = SnapshotByteSource::get((*this).source);
            let _cmp = cmp_eq_impl_u8_bytecode(relocate_marker_bytecode, Bytecode::RelocateSegment);
            rt::check!(_cmp, v8_fatal, c"relocate_marker_bytecode == Bytecode::kRelocateSegment");
            let tagged_slots_size_in_bits = size_in_bytes / TAGGED_SIZE;
            // The const_cast is unfortunate, but we promise not to mutate data.
            let data =
                SnapshotByteSource::data((*this).source).add(SnapshotByteSource::position((*this).source)) as *mut u8;
            rt::scoped!(BitSet, tagged_slots = BitSet::with_data(data, tagged_slots_size_in_bits as usize));
            Self::decode_tagged_slots(this, start, &raw const tagged_slots);
            let _cmp = cmp_le_impl_i32_lhs::<usize>(BitSet::size_in_bytes(&raw const tagged_slots), i32::MAX);
            rt::check!(_cmp, v8_fatal, c"tagged_slots.size_in_bytes() <= std::numeric_limits<int>::max()");
            SnapshotByteSource::advance((*this).source, BitSet::size_in_bytes(&raw const tagged_slots) as i32);
        }
    }

    #[inline]
    pub unsafe fn decode(self, encoded: EncodedTagged) -> usize {
        let page = self.page_at(encoded.page_index() as usize);
        ReadOnlyPage::offset_to_address(page, (encoded.offset() as i32 * TAGGED_SIZE) as usize)
    }

    #[inline]
    pub unsafe fn decode_tagged_slots(this: *mut Self, segment_start: usize, tagged_slots: *const BitSet) {
        let mut i: usize = 0;
        while i < BitSet::size_in_bits(tagged_slots) {
            'next: {
                // TODO(jgruber): Depending on sparseness, different iteration methods
                // could be more efficient.
                if !BitSet::contains(tagged_slots, i as i32) {
                    break 'next;
                }
                let slot_addr = segment_start.wrapping_add(i.wrapping_mul(TAGGED_SIZE as usize));
                let obj_addr = (*this).decode(EncodedTagged::from_address(slot_addr));
                let obj_ptr = obj_addr.wrapping_add(HEAP_OBJECT_TAG as usize);
                let dst = slot_addr as *mut u32;
                *dst = V8HeapCompressionScheme::compress_object(obj_ptr);
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn page_at(self, index: usize) -> *mut ReadOnlyPage {
        *vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::index(ReadOnlySpace::pages(self.ro_space()), index)
    }

    #[inline]
    pub unsafe fn deserialize_read_only_roots_table(this: *mut Self) {
        let mut roots = ReadOnlyRoots::from_isolate((*this).isolate);
        ReadOnlyRoots::init_from_static_roots_table(&raw mut roots, Isolate::cage_base((*this).isolate));
    }

    #[inline]
    pub unsafe fn ro_space(self) -> *mut ReadOnlySpace {
        ReadOnlyHeap::read_only_space(Isolate::read_only_heap(self.isolate))
    }
}

impl ReadOnlyDeserializer {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, data: *const SnapshotData, can_rehash: bool) {
        Deserializer::<Isolate>::construct(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::untrusted_payload(data),
            SnapshotData::trusted_payload(data),
            SerializedData::get_magic_number(data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::Trusted,
        );
        *(this as *mut *const rt::Table) = rt::table!(READ_ONLY_DESERIALIZER_VTABLE);
    }

    pub unsafe fn deserialize_into_isolate(this: *mut Self) {
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                Counters::snapshot_deserialize_rospace(Isolate::counters(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>
                ))),
                std::ptr::null_mut::<Isolate>()
            )
        );
        let _scope =
            rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        ReadOnlyHeapImageDeserializer::deserialize(
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>),
        );
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            HashSeed::initialize_roots(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        }
        Self::post_process_new_objects(this);
        let roots = ReadOnlyRoots::from_isolate(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        ReadOnlyRoots::verify_name_for_protectors_pages(&raw const roots);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            Deserializer::<Isolate>::rehash(this as *mut Deserializer<Isolate>);
        }
        if V8_FLAGS.profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(c"[Deserializing read-only space (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }
}

pub unsafe fn no_external_references_callback() {
    // The following check will trigger if a function or object template with
    // references to native functions have been deserialized from snapshot, but
    // no actual external references were provided when the isolate was created.
    fatal!(c"No external references provided via API")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPostProcessor {
    pub isolate: *mut Isolate,
    pub embedded_data: EmbeddedData,
    pub external_pointer_slots: vector<ExternalPointerSlot, allocator<ExternalPointerSlot>>,
}

impl ObjectPostProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::destroy(&raw mut (*this).external_pointer_slots);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate,
            embedded_data: rt::room!(EmbeddedData),
            external_pointer_slots: rt::room!(vector<ExternalPointerSlot, allocator<ExternalPointerSlot>>),
        };
        this.embedded_data = EmbeddedData::from_blob_with_isolate(this.isolate);
        this.external_pointer_slots = vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::new();
        this
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {
        if Builtins::kCodeObjectsAreInROSpace {
            Builtins::MarkInitialized(Isolate::builtins((*this).isolate));
        }
        rt::scoped!(vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>, registry = vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::new());
        vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::reserve(
            &raw mut registry,
            vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::size(
                &raw const (*this).external_pointer_slots,
            ),
        );
        for slot in rt::each(
            vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::begin_mut(
                &raw mut (*this).external_pointer_slots,
            )
            .__i,
            vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::end_mut(
                &raw mut (*this).external_pointer_slots,
            )
            .__i,
        ) {
            vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::emplace_back_5::<
                u32,
                usize,
                ExternalPointerTag,
            >(
                &raw mut registry,
                (*slot).relaxed_load_handle(),
                ExternalPointerSlot::load(slot, IsolateForSandbox::new::<Isolate>((*this).isolate)),
                (*slot).exact_tag(),
            );
        }
        ReadOnlyArtifacts::set_external_pointer_registry(
            Isolate::read_only_artifacts((*this).isolate),
            &raw mut registry,
        );
    }

    #[inline(always)]
    pub unsafe fn post_process_if_needed(this: *mut Self, o: TaggedHeapObject, instance_type: InstanceType) {
        if is_accessor_info(instance_type) {
            Self::post_process_accessor_info(
                this,
                cast::<TaggedHeapObject, Tagged<AccessorInfo>, AccessorInfo, HeapObject>(o),
            );
            return;
        }
        if is_interceptor_info(instance_type) {
            Self::post_process_interceptor_info(
                this,
                cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(o),
            );
            return;
        }
        if is_js_external_object(instance_type) {
            Self::post_process_js_external_object(
                this,
                cast::<TaggedHeapObject, Tagged<JSExternalObject>, JSExternalObject, HeapObject>(o),
            );
            return;
        }
        if is_function_template_info(instance_type) {
            Self::post_process_function_template_info(
                this,
                cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(o),
            );
            return;
        }
        if is_code(instance_type) {
            Self::post_process_code(this, trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(o));
            return;
        }
        // If we reach here, no postprocessing is needed for this object.
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_any_external_reference_at(this: *const Self, index: i32, is_api_reference: bool) -> usize {
        if is_api_reference {
            let refs = Isolate::api_external_references((*this).isolate);
            let address: usize = if refs.is_null() {
                rt::fn_address(no_external_references_callback as unsafe fn())
            } else {
                *refs.offset(index as isize) as usize
            };
            return address;
        }
        // Note we allow `address` to be NULL_ADDRESS since some of our tests
        // rely on this (e.g. when testing an incompletely initialized ER table).
        ExternalReferenceTable::address(Isolate::external_reference_table_unsafe((*this).isolate), index as u32)
    }

    #[inline]
    pub unsafe fn decode_external_pointer_slot(this: *mut Self, host: TaggedHeapObject, mut slot: ExternalPointerSlot) {
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = DisallowGarbageCollection::new();
        let encoded = EncodedExternalReference::from_uint32(
            ExternalPointerSlot::get_content_as_index_after_deserialization(&raw mut slot, no_gc),
        );
        let slot_value =
            Self::get_any_external_reference_at(this, encoded.index() as i32, encoded.is_api_reference() != 0);
        let tag = encoded.tag() as ExternalPointerTag;
        ExternalPointerSlot::init(
            &raw mut slot,
            IsolateForSandbox::new::<Isolate>((*this).isolate),
            host,
            slot_value,
            tag,
        );
        // Register these slots during deserialization s.t. later isolates (which
        // share the RO space we are currently deserializing) can properly
        // initialize their external pointer table RO space. Note that slot values
        // are only fully finalized at the end of deserialization, thus we only
        // register the slot itself now and read the handle/value in Finalize.
        //
        // We have to create a new ExternalPointerSlot here because the incoming
        // ExternalPointerSlot has a tag range, but here we need an exact tag.
        vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::emplace_back_13(
            &raw mut (*this).external_pointer_slots,
            ExternalPointerSlot::with_ptr(slot.base.address(), tag),
        );
    }

    #[inline]
    pub unsafe fn decode_lazily_initialized_external_pointer_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        mut slot: ExternalPointerSlot,
    ) {
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = DisallowGarbageCollection::new();
        let encoded = EncodedExternalReference::from_uint32(
            ExternalPointerSlot::get_content_as_index_after_deserialization(&raw mut slot, no_gc),
        );
        let slot_value =
            Self::get_any_external_reference_at(this, encoded.index() as i32, encoded.is_api_reference() != 0);
        if slot_value == NULL_ADDRESS {
            ExternalPointerSlot::init_lazily_initialized(&raw mut slot);
        } else {
            let tag = encoded.tag() as ExternalPointerTag;
            ExternalPointerSlot::init(
                &raw mut slot,
                IsolateForSandbox::new::<Isolate>((*this).isolate),
                host,
                slot_value,
                tag,
            );
            // Register these slots during deserialization s.t. later isolates (which
            // share the RO space we are currently deserializing) can properly
            // initialize their external pointer table RO space. Note that slot values
            // are only fully finalized at the end of deserialization, thus we only
            // register the slot itself now and read the handle/value in Finalize.
            //
            // We have to create a new ExternalPointerSlot here because the incoming
            // ExternalPointerSlot has a tag range, but here we need an exact tag.
            vector::<ExternalPointerSlot, allocator<ExternalPointerSlot>>::emplace_back_13(
                &raw mut (*this).external_pointer_slots,
                ExternalPointerSlot::with_ptr(slot.base.address(), tag),
            );
        }
    }

    #[inline]
    pub unsafe fn post_process_accessor_info(this: *mut Self, o: Tagged<AccessorInfo>) {
        Self::decode_external_pointer_slot(
            this,
            o.base,
            HeapObject::raw_external_pointer_field(
                o.arrow() as *const HeapObject,
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
        Self::decode_external_pointer_slot(
            this,
            o.base,
            HeapObject::raw_external_pointer_field(
                o.arrow() as *const HeapObject,
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        AccessorInfo::restore_callback_redirection_after_deserialization(
            o.arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        );
    }

    #[inline]
    pub unsafe fn post_process_interceptor_info(this: *mut Self, o: Tagged<InterceptorInfo>) {
        let is_named = InterceptorInfo::is_named(o.arrow());
        if is_named {
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            Self::decode_lazily_initialized_external_pointer_slot(
                this,
                o.base,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
        InterceptorInfo::restore_callback_redirection_after_deserialization(
            o.arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        );
    }

    #[inline]
    pub unsafe fn post_process_js_external_object(this: *mut Self, o: Tagged<JSExternalObject>) {
        Self::decode_external_pointer_slot(
            this,
            o.base,
            ExternalPointerSlot::with_tag_range(&raw mut (*o.arrow()).value, EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn post_process_function_template_info(this: *mut Self, o: Tagged<FunctionTemplateInfo>) {
        Self::decode_external_pointer_slot(
            this,
            o.base,
            ExternalPointerSlot::from_58_58(&raw mut (*o.arrow()).callback),
        );
        FunctionTemplateInfo::restore_callback_redirection_after_deserialization(
            o.arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        );
    }

    #[inline]
    pub unsafe fn post_process_code(this: *mut Self, o: Tagged<Code>) {
        ExposedTrustedObject::init_and_publish(o.arrow() as *mut ExposedTrustedObject, (*this).isolate);
        CodeWrapper::set_code(Code::wrapper(o.arrow()).arrow(), o, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // RO space only contains builtin Code objects which don't have an
        // attached InstructionStream.
        let builtin = Code::builtin_id(o.arrow());
        Builtins::set_code(Isolate::builtins((*this).isolate), builtin, o);
        // Mark disabled builtins as such (RO space serializer resets this flag).
        if Builtins::IsDisabled(builtin) {
            Code::set_is_disabled_builtin(o.arrow(), true);
        }
        Code::set_instruction_start_for_off_heap_builtin(
            o.arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
            EmbeddedData::instruction_start_of(&raw const (*this).embedded_data, builtin),
        );
    }
}

impl rt::Destroy for ObjectPostProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPostProcessor) { ObjectPostProcessor::destroy(this) }
}

impl ReadOnlyDeserializer {
    pub unsafe fn post_process_new_objects(this: *mut Self) {
        // Since we are not deserializing individual objects we need to scan the
        // heap and search for objects that need post-processing.
        //
        // See also Deserializer<IsolateT>::post_process_new_object.

        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(
            &raw mut (*Isolate::external_pointer_table(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )))
            .base
            .base
            .base
            .base,
        ));
        let _trusted_unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(
            &raw mut (*Isolate::trusted_pointer_table(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )))
            .base
            .base
            .base,
        ));
        rt::scoped!(
            ObjectPostProcessor,
            post_processor =
                ObjectPostProcessor::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
        );
        rt::local!(
            it = ReadOnlyHeapObjectIterator::construct(Isolate::read_only_heap(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>
            )))
        );
        rt::scoped!(vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>, trusted_pointer_entries = vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::new());
        vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::reserve(
            &raw mut trusted_pointer_entries,
            crate::builtin_definitions::COUNT as usize,
        );
        let mut o = ReadOnlyHeapObjectIterator::next(it);
        while !o.is_null() {
            'next: {
                if is_inaccessible(o) {
                    break 'next;
                }
                let instance_type = Map::instance_type(HeapObject::map(o.arrow()).arrow());
                if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
                    if is_string(instance_type) {
                        let str_ = cast::<TaggedHeapObject, Tagged<String>, String, HeapObject>(o);
                        Name::set_raw_hash_field(str_.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
                        Name::ensure_hash(str_.arrow() as *mut Name);
                    } else if HeapObject::needs_rehashing_with_instance_type(o.arrow(), instance_type) {
                        Deserializer::<Isolate>::push_object_to_rehash(
                            this as *mut Deserializer<Isolate>,
                            direct_handle_tagged::<TaggedHeapObject, HeapObject>(
                                o,
                                Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
                            ),
                        );
                    }
                }
                ObjectPostProcessor::post_process_if_needed(&raw mut post_processor, o, instance_type);
                if is_exposed_trusted_object(o) {
                    let shared = SharedFlag::new(HeapLayout::in_any_shared_space(o));
                    let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
                    let exposed = trusted_cast::<
                        TaggedHeapObject,
                        Tagged<ExposedTrustedObject>,
                        ExposedTrustedObject,
                        HeapObject,
                    >(o);
                    let handle = ExposedTrustedObject::self_trusted_pointer_handle(exposed.arrow());
                    vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::emplace_back_5::<
                        u32,
                        usize,
                        TrustedPointerTag,
                    >(&raw mut trusted_pointer_entries, handle, exposed.base.base.ptr(), tag);
                }
            }
            o = ReadOnlyHeapObjectIterator::next(it);
        }
        ObjectPostProcessor::finalize(&raw mut post_processor);
        ReadOnlyArtifacts::set_trusted_pointer_registry(
            Isolate::read_only_artifacts(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            &raw mut trusted_pointer_entries,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/read_only_deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
