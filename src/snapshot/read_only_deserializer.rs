// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-deserializer.cc, src/snapshot/read-only-deserializer.h

use std::ptr;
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
use crate::src::base::logging::{check_eq, check_le, cmp_le_impl_lhs_i32, fatal, unreachable, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{HandleScope, direct_handle_tagged};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_heap::ReadOnlyHeapObjectIterator;
use crate::src::heap::read_only_spaces::{
    ExternalPointerRegistryEntry, ReadOnlyPage, ReadOnlySpace, TrustedPointerRegistryEntry,
};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::{HeapObject, is_exposed_trusted_object};
use crate::src::objects::instance_type::{
    InstanceType, is_accessor_info, is_code, is_function_template_info, is_interceptor_info, is_js_external_object,
    is_string,
};
use crate::src::objects::js_objects::{EXTERNAL_OBJECT_VALUE_TAG_RANGE, JSExternalObject};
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
use crate::src::sandbox::trusted_pointer_tag::trusted_pointer_tag_from_instance_type;
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::read_only_serializer_deserializer::{BitSet, Bytecode, EncodedExternalReference, EncodedTagged};
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::printf;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Deserializes the read-only blob and creates the read-only roots table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyDeserializer {
    pub base: Deserializer<Isolate>,
}

rt::derives!(ReadOnlyDeserializer, base: Deserializer<Isolate>);

impl ReadOnlyDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) { Deserializer::<Isolate>::destroy(self); }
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
    unsafe fn destroy(this: *mut ReadOnlyDeserializer) { ReadOnlyDeserializer::destroy(&*this) }
}

pub static READ_ONLY_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<ReadOnlyDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ReadOnlyDeserializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).visit_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).synchronize(SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageDeserializer {
    pub source: Ptr<SnapshotByteSource>,
    pub isolate: Ptr<Isolate>,
}

impl ReadOnlyHeapImageDeserializer {
    #[inline]
    pub unsafe fn deserialize(isolate: Ptr<Isolate>, source: Ptr<SnapshotByteSource>) {
        Ptr::to(&mut Self::new(isolate, source)).deserialize_impl();
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, source: Ptr<SnapshotByteSource>) -> Self { Self { source, isolate } }

    #[inline]
    pub unsafe fn deserialize_impl(&self) {
        loop {
            let bytecode_as_int = self.source.get() as i32;
            // DCHECK_LT(bytecode_as_int, ro::kNumberOfBytecodes);
            match Bytecode::from_raw(bytecode_as_int as u32) {
                Bytecode::AllocatePage => {
                    self.allocate_page(false);
                }
                Bytecode::AllocatePageAt => {
                    self.allocate_page(true);
                }
                Bytecode::Segment => {
                    self.deserialize_segment();
                }
                Bytecode::RelocateSegment => {
                    // Handled together with Segment.
                    unreachable!();
                }
                Bytecode::ReadOnlyRootsTable => {
                    self.deserialize_read_only_roots_table();
                }
                Bytecode::FinalizeReadOnlySpace => {
                    self.ro_space().finalize_space_for_deserialization(self.source.get_uint30() as i32);
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn allocate_page(&self, fixed_offset: bool) {
        check_eq!(true, fixed_offset, c"true == fixed_offset");
        let expected_page_index = self.source.get_uint30() as usize;
        let area_size_in_bytes = self.source.get_uint30() as usize;
        let actual_page_index: usize = if fixed_offset {
            let compressed_page_addr = self.source.get_uint32();
            let pos = self.isolate.cage_base().wrapping_add(compressed_page_addr as usize);
            self.ro_space().allocate_next_page_at(pos)
        } else {
            self.ro_space().allocate_next_page()
        };
        check_eq!(actual_page_index, expected_page_index, c"actual_page_index == expected_page_index");
        self.ro_space().initialize_page_for_deserialization(self.page_at(actual_page_index), area_size_in_bytes);
    }

    #[inline]
    pub unsafe fn deserialize_segment(&self) {
        let page_index = self.source.get_uint30();
        let page = self.page_at(page_index as usize);
        // Copy over raw contents.
        let start = page.area_start().wrapping_add(self.source.get_uint30() as usize);
        let size_in_bytes = self.source.get_uint30() as i32;
        check_le!(
            start.wrapping_add(size_in_bytes as usize),
            page.area_end(),
            c"start + size_in_bytes <= page->area_end()"
        );
        OS::prepare_for_writing(Ptr::new(start as *mut rt::c_void), size_in_bytes as usize);
        self.source.copy_raw(Ptr::new(start as *mut rt::c_void), size_in_bytes as usize);
        if !true {
            let relocate_marker_bytecode = self.source.get();
            let _cmp = relocate_marker_bytecode as i32 == Bytecode::RelocateSegment as i32;
            rt::check!(_cmp, v8_fatal, c"relocate_marker_bytecode == Bytecode::kRelocateSegment");
            let tagged_slots_size_in_bits = size_in_bytes / TAGGED_SIZE;
            // The const_cast is unfortunate, but we promise not to mutate data.
            let data = self.source.data().add(self.source.position());
            rt::scoped!(BitSet, tagged_slots = BitSet::with_data(data, tagged_slots_size_in_bits as usize));
            self.decode_tagged_slots(start, tagged_slots.p());
            let _cmp = cmp_le_impl_lhs_i32(tagged_slots.size_in_bytes(), i32::MAX);
            rt::check!(_cmp, v8_fatal, c"tagged_slots.size_in_bytes() <= std::numeric_limits<int>::max()");
            self.source.advance(tagged_slots.size_in_bytes() as i32);
        }
    }

    #[inline]
    pub unsafe fn decode(self, encoded: EncodedTagged) -> usize {
        let page = self.page_at(encoded.page_index() as usize);
        page.offset_to_address((encoded.offset() as i32 * TAGGED_SIZE) as usize)
    }

    #[inline]
    pub unsafe fn decode_tagged_slots(&self, segment_start: usize, tagged_slots: Ptr<BitSet>) {
        rt::dcheck!(!true);
        let mut i: usize = 0;
        while i < tagged_slots.size_in_bits() {
            'next: {
                // TODO(jgruber): Depending on sparseness, different iteration methods
                // could be more efficient.
                if !tagged_slots.contains(i as i32) {
                    break 'next;
                }
                let slot_addr = segment_start.wrapping_add(i.wrapping_mul(TAGGED_SIZE as usize));
                let obj_addr = self.decode(EncodedTagged::from_address(slot_addr));
                let obj_ptr = obj_addr.wrapping_add(HEAP_OBJECT_TAG as usize);
                let dst = Ptr::new(slot_addr as *mut u32);
                *dst.m() = V8HeapCompressionScheme::compress_object(obj_ptr);
            }
            i += 1;
        }
    }

    #[inline]
    // DCHECK_LT(index, ro_space()->pages().size());
    pub unsafe fn page_at(self, index: usize) -> Ptr<ReadOnlyPage> { *self.ro_space().pages().index(index) }

    #[inline]
    pub unsafe fn deserialize_read_only_roots_table(&self) {
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        roots.init_from_static_roots_table(self.isolate.cage_base());
    }

    #[inline]
    pub unsafe fn ro_space(self) -> Ptr<ReadOnlySpace> { self.isolate.read_only_heap().read_only_space() }
}

impl ReadOnlyDeserializer {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, data: Ptr<SnapshotData>, can_rehash: bool) {
        Deserializer::<Isolate>::construct(
            self,
            isolate,
            data.untrusted_payload(),
            data.trusted_payload(),
            data.get_magic_number(),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::Trusted,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(READ_ONLY_DESERIALIZER_VTABLE));
    }

    pub unsafe fn deserialize_into_isolate(&self) {
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                self.isolate().counters().snapshot_deserialize_rospace(),
                Ptr::null()
            )
        );
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        ReadOnlyHeapImageDeserializer::deserialize(self.isolate(), self.source());
        if self.should_rehash() {
            HashSeed::initialize_roots(self.isolate());
        }
        self.post_process_new_objects();
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        roots.verify_name_for_protectors_pages();
        if self.should_rehash() {
            self.rehash();
        }
        if V8_FLAGS.profile_deserialization.to_value() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = self.source().length();
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Deserializing read-only space (%zu bytes) took %0.3f ms]\n".p(), rt::va!(bytes, ms));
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
    pub isolate: Ptr<Isolate>,
    pub embedded_data: EmbeddedData,
    pub external_pointer_slots: vector<ExternalPointerSlot, allocator<ExternalPointerSlot>>,
}

impl ObjectPostProcessor {
    #[inline]
    pub unsafe fn destroy(&self) { self.external_pointer_slots.destroy(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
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
    pub unsafe fn finalize(&self) {
        if Builtins::kCodeObjectsAreInROSpace {
            self.isolate.builtins().MarkInitialized();
        }
        rt::scoped!(vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>, registry = vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::new());
        registry.reserve(self.external_pointer_slots.size());
        for slot in rt::each(self.external_pointer_slots.begin_mut().__i, self.external_pointer_slots.end_mut().__i) {
            registry.emplace_back_with_3_args(
                slot.relaxed_load_handle(),
                slot.load(IsolateForSandbox::from_isolate(self.isolate)),
                slot.exact_tag(),
            );
        }
        self.isolate.read_only_artifacts().set_external_pointer_registry(registry.p());
    }

    #[inline(always)]
    pub unsafe fn post_process_if_needed(&self, o: TaggedHeapObject, instance_type: InstanceType) {
        // DCHECK_EQ(o->map()->instance_type(), instance_type);
        if is_accessor_info(instance_type) {
            self.post_process_accessor_info(cast::<AccessorInfo, HeapObject, _, _>(o));
            return;
        }
        if is_interceptor_info(instance_type) {
            self.post_process_interceptor_info(cast::<InterceptorInfo, HeapObject, _, _>(o));
            return;
        }
        if is_js_external_object(instance_type) {
            self.post_process_js_external_object(cast::<JSExternalObject, HeapObject, _, _>(o));
            return;
        }
        if is_function_template_info(instance_type) {
            self.post_process_function_template_info(cast::<FunctionTemplateInfo, HeapObject, _, _>(o));
            return;
        }
        if is_code(instance_type) {
            self.post_process_code(trusted_cast::<Code, HeapObject, _, _>(o));
            return;
        }
        // If we reach here, no postprocessing is needed for this object.
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_any_external_reference_at(&self, index: i32, is_api_reference: bool) -> usize {
        if is_api_reference {
            let refs = self.isolate.api_external_references();
            let address: usize = if refs.is_null() {
                rt::fn_address(no_external_references_callback as unsafe fn())
            } else {
                *refs.offset(index as isize) as usize
            };
            rt::dcheck!(address != NULL_ADDRESS);
            return address;
        }
        // Note we allow `address` to be NULL_ADDRESS since some of our tests
        // rely on this (e.g. when testing an incompletely initialized ER table).
        self.isolate.external_reference_table_unsafe().address(index as u32)
    }

    #[inline]
    pub unsafe fn decode_external_pointer_slot(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = DisallowGarbageCollection::new();
        let encoded = EncodedExternalReference::from_uint32(slot.get_content_as_index_after_deserialization(no_gc));
        let slot_value = self.get_any_external_reference_at(encoded.index() as i32, encoded.is_api_reference() != 0);
        let tag = encoded.tag() as ExternalPointerTag;
        slot.init(IsolateForSandbox::from_isolate(self.isolate), host, slot_value, tag);
        // Register these slots during deserialization s.t. later isolates (which
        // share the RO space we are currently deserializing) can properly
        // initialize their external pointer table RO space. Note that slot values
        // are only fully finalized at the end of deserialization, thus we only
        // register the slot itself now and read the handle/value in Finalize.
        //
        // We have to create a new ExternalPointerSlot here because the incoming
        // ExternalPointerSlot has a tag range, but here we need an exact tag.
        self.external_pointer_slots
            .emplace_back_with_arg::<ExternalPointerSlot, _>(ExternalPointerSlot::with_ptr(slot.address(), tag));
    }

    #[inline]
    pub unsafe fn decode_lazily_initialized_external_pointer_slot(
        &self,
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
    ) {
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = DisallowGarbageCollection::new();
        let encoded = EncodedExternalReference::from_uint32(slot.get_content_as_index_after_deserialization(no_gc));
        let slot_value = self.get_any_external_reference_at(encoded.index() as i32, encoded.is_api_reference() != 0);
        if slot_value == NULL_ADDRESS {
            slot.init_lazily_initialized();
        } else {
            let tag = encoded.tag() as ExternalPointerTag;
            slot.init(IsolateForSandbox::from_isolate(self.isolate), host, slot_value, tag);
            // Register these slots during deserialization s.t. later isolates (which
            // share the RO space we are currently deserializing) can properly
            // initialize their external pointer table RO space. Note that slot values
            // are only fully finalized at the end of deserialization, thus we only
            // register the slot itself now and read the handle/value in Finalize.
            //
            // We have to create a new ExternalPointerSlot here because the incoming
            // ExternalPointerSlot has a tag range, but here we need an exact tag.
            self.external_pointer_slots
                .emplace_back_with_arg::<ExternalPointerSlot, _>(ExternalPointerSlot::with_ptr(slot.address(), tag));
        }
    }

    #[inline]
    pub unsafe fn post_process_accessor_info(&self, o: Tagged<AccessorInfo>) {
        self.decode_external_pointer_slot(
            o.base,
            o.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
        self.decode_external_pointer_slot(
            o.base,
            o.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        o.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate));
    }

    #[inline]
    pub unsafe fn post_process_interceptor_info(&self, o: Tagged<InterceptorInfo>) {
        let is_named = o.is_named();
        if is_named {
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            self.decode_lazily_initialized_external_pointer_slot(
                o.base,
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
        o.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate));
    }

    #[inline]
    pub unsafe fn post_process_js_external_object(&self, o: Tagged<JSExternalObject>) {
        self.decode_external_pointer_slot(
            o.base,
            ExternalPointerSlot::with_tag_range(o.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn post_process_function_template_info(&self, o: Tagged<FunctionTemplateInfo>) {
        self.decode_external_pointer_slot(o.base, ExternalPointerSlot::from_58_58(o.callback.p()));
        o.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate));
    }

    #[inline]
    pub unsafe fn post_process_code(&self, o: Tagged<Code>) {
        o.init_and_publish(self.isolate);
        o.wrapper().set_code(o, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // RO space only contains builtin Code objects which don't have an
        // attached InstructionStream.
        // DCHECK(o->is_builtin());
        // DCHECK(!o->has_instruction_stream());
        let builtin = o.builtin_id();
        self.isolate.builtins().set_code(builtin, o);
        // Mark disabled builtins as such (RO space serializer resets this flag).
        // DCHECK(!o->is_disabled_builtin());
        if Builtins::IsDisabled(builtin) {
            o.set_is_disabled_builtin(true);
        }
        o.set_instruction_start_for_off_heap_builtin(
            IsolateForSandbox::from_isolate(self.isolate),
            self.embedded_data.instruction_start_of(builtin),
        );
    }
}

impl rt::Destroy for ObjectPostProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPostProcessor) { ObjectPostProcessor::destroy(&*this) }
}

impl ReadOnlyDeserializer {
    pub unsafe fn post_process_new_objects(&self) {
        // Since we are not deserializing individual objects we need to scan the
        // heap and search for objects that need post-processing.
        //
        // See also Deserializer<IsolateT>::PostProcessNewObject.

        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(
            self.isolate().external_pointer_table().base.base.base.base.p(),
        ));
        let _trusted_unseal_scope =
            rt::scoped(UnsealReadOnlySegmentScope::new(self.isolate().trusted_pointer_table().base.base.base.p()));
        rt::scoped!(ObjectPostProcessor, post_processor = ObjectPostProcessor::new(self.isolate()));
        rt::local!(it = ReadOnlyHeapObjectIterator::construct(self.isolate().read_only_heap()));
        rt::scoped!(vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>, trusted_pointer_entries = vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::new());
        trusted_pointer_entries.reserve(crate::builtin_definitions::COUNT as usize);
        let mut o = it.next();
        while !o.is_null() {
            'next: {
                if is_inaccessible(o) {
                    break 'next;
                }
                let instance_type = o.map().instance_type();
                if self.should_rehash() {
                    if is_string(instance_type) {
                        let str_ = cast::<String, HeapObject, _, Tagged<String>>(o);
                        str_.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
                        str_.ensure_hash();
                    } else if o.needs_rehashing_with_instance_type(instance_type) {
                        self.push_object_to_rehash(direct_handle_tagged(o, self.isolate()));
                    }
                }
                post_processor.post_process_if_needed(o, instance_type);
                if is_exposed_trusted_object(o) {
                    let shared = SharedFlag::new(HeapLayout::in_any_shared_space(o));
                    let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
                    let exposed = trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(o);
                    let handle = exposed.self_trusted_pointer_handle();
                    trusted_pointer_entries.emplace_back_with_3_args(handle, exposed.base.base.ptr(), tag);
                }
            }
            o = it.next();
        }
        post_processor.finalize();
        self.isolate().read_only_artifacts().set_trusted_pointer_registry(trusted_pointer_entries.p());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/read_only_deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
