// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-serializer.cc, src/snapshot/read-only-serializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    ACCESSOR_INFO_GETTER_TAG, ACCESSOR_INFO_SETTER_TAG, API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG, API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG,
    API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG, API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG, API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG,
    API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG, API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG, API_NAMED_PROPERTY_DELETER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG, API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG,
    API_NAMED_PROPERTY_GETTER_CALLBACK_TAG, API_NAMED_PROPERTY_QUERY_CALLBACK_TAG,
    API_NAMED_PROPERTY_SETTER_CALLBACK_TAG, CppHeapPointerTagRange, ExternalPointerTag,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::optional::optional;
use crate::lib::vector::vector;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq_3, check_lt_3, cmp_eq_impl_10, unreachable, v8_fatal};
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, TAGGED_SIZE, TrustedPointerMode};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::read_only_heap::{
    ReadOnlyHeap, ReadOnlyHeapObjectIterator, ReadOnlyPageObjectIterator, SkipFreeSpaceOrFiller,
};
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::heap::visit_object::visit_object;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{cast, trusted_cast, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{
    is_accessor_info, is_code, is_function_template_info, is_interceptor_info, is_js_external_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_objects::{EXTERNAL_OBJECT_VALUE_TAG_RANGE, JSExternalObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_inaccessible;
use crate::src::objects::slots::{ExternalPointerSlot, SLOT_DATA_SIZE_U32, SlotBase, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::read_only_serializer_deserializer::{BitSet, Bytecode, EncodedExternalReference, EncodedTagged};
use crate::src::snapshot::references::SnapshotSpace;
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::Serializer;
use crate::src::snapshot::serializer_deserializer::SerializerDeserializerSlotType;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::print_f;
use crate::src::wasm::wasm_objects::WasmNull;
use rt::offset_of;

/// TODO(jgruber): Now that this does a memcpy-style serialization, there is no
/// longer a fundamental reason to inherit from RootsSerializer. It's still
/// convenient though because callers expect parts of the Serializer interface
/// (e.g.: rehashability, serialization statistics, blob creation).
/// Consider removing this inheritance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySerializer {
    pub base: RootsSerializer,
}

impl ReadOnlySerializer {
    #[inline]
    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        o: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySerializerVtable {
    pub destroy: unsafe fn(*mut ReadOnlySerializer),
    pub delete: unsafe fn(*mut ReadOnlySerializer),
    pub visit_root_pointers: unsafe fn(*mut ReadOnlySerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ReadOnlySerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ReadOnlySerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ReadOnlySerializer, usize, usize),
    pub synchronize: unsafe fn(*mut ReadOnlySerializer, u32),
    pub collector: unsafe fn(*const ReadOnlySerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut ReadOnlySerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut ReadOnlySerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut ReadOnlySerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const ReadOnlySerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut ReadOnlySerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut ReadOnlySerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for ReadOnlySerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySerializer) { ReadOnlySerializer::destroy(this) }
}

pub static READ_ONLY_SERIALIZER_VTABLE: rt::Const<(rt::VTable<ReadOnlySerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReadOnlySerializerVtable {
            destroy: ReadOnlySerializer::destroy,
            delete: |p0| unsafe {
                ReadOnlySerializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootsSerializer::visit_root_pointers(
                    p0 as *mut RootsSerializer,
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
                RootsSerializer::synchronize(p0 as *mut RootsSerializer, SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Serializer::serialize_deferred_object(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                ReadOnlySerializer::serialize_object_impl(
                    p0,
                    rt::same_bytes(p1),
                    SerializerDeserializerSlotType::from_raw(p2),
                )
            },
            must_be_deferred: |p0, p1| unsafe {
                Serializer::must_be_deferred(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Serializer::serialize_sliced_strings_as_sequential_strings(p0 as *const Serializer)
            },
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer_mut(p0 as *mut Serializer) },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Serializer::serialize_trusted_external_reference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

/// Preprocess an object to prepare it for serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreProcessor {
    pub isolate: *mut Isolate,
    pub extref_encoder: ExternalReferenceEncoder,
}

impl ObjectPreProcessor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        ExternalReferenceEncoder::construct(&raw mut (*this).extref_encoder, isolate);
    }

    #[inline]
    pub unsafe fn pre_process_if_needed(this: *mut Self, o: TaggedHeapObject) {
        let itype = Map::instance_type(HeapObject::map(o.arrow()).arrow());
        if is_accessor_info(itype) {
            Self::pre_process_accessor_info(
                this,
                cast::<TaggedHeapObject, Tagged<AccessorInfo>, AccessorInfo, HeapObject>(o),
            );
            return;
        }
        if is_interceptor_info(itype) {
            Self::pre_process_interceptor_info(
                this,
                cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(o),
            );
            return;
        }
        if is_js_external_object(itype) {
            Self::pre_process_js_external_object(
                this,
                cast::<TaggedHeapObject, Tagged<JSExternalObject>, JSExternalObject, HeapObject>(o),
            );
            return;
        }
        if is_function_template_info(itype) {
            Self::pre_process_function_template_info(
                this,
                cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(o),
            );
            return;
        }
        if is_code(itype) {
            Self::pre_process_code(this, trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(o));
            return;
        }
        // If we reach here, no preprocessing is needed for this object.
    }

    #[inline]
    pub unsafe fn encode_external_pointer_slot(this: *mut Self, mut slot: ExternalPointerSlot) {
        let value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new::<Isolate>((*this).isolate));
        Self::encode_external_pointer_slot_with_value(this, slot, value);
    }

    #[inline]
    pub unsafe fn encode_external_pointer_slot_with_value(
        this: *mut Self,
        mut slot: ExternalPointerSlot,
        value: usize,
    ) {
        // Note it's possible that `value != slot.load(...)`, e.g. after
        // AccessorInfo::remove_callback_redirection_for_serialization() and other
        // similar functions.
        let encoder_value = ExternalReferenceEncoder::encode(&raw const (*this).extref_encoder, value);
        let encoded =
            EncodedExternalReference::new(slot.exact_tag(), encoder_value.is_from_api(), encoder_value.index());
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = DisallowGarbageCollection::new();
        ExternalPointerSlot::replace_content_with_index_for_serialization(
            &raw mut slot,
            no_gc,
            EncodedExternalReference::to_uint32(&raw const encoded),
        );
    }

    #[inline]
    pub unsafe fn encode_external_pointer_slot_with_tag_range(this: *mut Self, mut slot: ExternalPointerSlot) {
        let value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new::<Isolate>((*this).isolate));
        let tag = ExternalPointerSlot::load_tag(&raw mut slot, IsolateForSandbox::new::<Isolate>((*this).isolate));
        let encoder_value = ExternalReferenceEncoder::encode(&raw const (*this).extref_encoder, value);
        let encoded = EncodedExternalReference::new(tag, encoder_value.is_from_api(), encoder_value.index());
        let no_gc = DisallowGarbageCollection::new();
        ExternalPointerSlot::replace_content_with_index_for_serialization(
            &raw mut slot,
            no_gc,
            EncodedExternalReference::to_uint32(&raw const encoded),
        );
    }

    #[inline]
    pub unsafe fn pre_process_accessor_info(this: *mut Self, o: Tagged<AccessorInfo>) {
        Self::encode_external_pointer_slot_with_value(
            this,
            HeapObject::raw_external_pointer_field(
                o.arrow() as *const HeapObject,
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
            AccessorInfo::getter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
        ); // Pass the non-redirected value.
        Self::encode_external_pointer_slot(
            this,
            HeapObject::raw_external_pointer_field(
                o.arrow() as *const HeapObject,
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn pre_process_interceptor_info(this: *mut Self, o: Tagged<InterceptorInfo>) {
        let is_named = InterceptorInfo::is_named(o.arrow());
        if is_named {
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
                InterceptorInfo::named_getter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
                InterceptorInfo::named_setter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
                InterceptorInfo::named_query(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
                InterceptorInfo::named_descriptor(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
                InterceptorInfo::named_deleter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
                InterceptorInfo::named_enumerator(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
                InterceptorInfo::named_definer(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
        } else {
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_getter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_setter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_query(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_descriptor(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_deleter(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_enumerator(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_definer(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_index_of(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            );
            Self::encode_external_pointer_slot_with_value(
                this,
                HeapObject::raw_external_pointer_field(
                    o.arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
                InterceptorInfo::indexed_iterable_to_list(
                    o.arrow(),
                    IsolateForSandbox::new::<Isolate>((*this).isolate),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn pre_process_js_external_object(this: *mut Self, o: Tagged<JSExternalObject>) {
        let value_slot =
            ExternalPointerSlot::with_tag_range(&raw mut (*o.arrow()).value, EXTERNAL_OBJECT_VALUE_TAG_RANGE);
        Self::encode_external_pointer_slot_with_tag_range(this, value_slot);
    }

    #[inline]
    pub unsafe fn pre_process_function_template_info(this: *mut Self, o: Tagged<FunctionTemplateInfo>) {
        Self::encode_external_pointer_slot_with_value(
            this,
            ExternalPointerSlot::from_58_58(&raw mut (*o.arrow()).callback),
            FunctionTemplateInfo::callback(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
        ); // Pass the non-redirected value.
    }

    #[inline]
    pub unsafe fn pre_process_code(this: *mut Self, o: Tagged<Code>) {
        // Clear disabled builtin flag to make snapshot state predictable.
        if Code::is_builtin(o.arrow()) {
            Code::set_is_disabled_builtin(o.arrow(), false);
            // Builtins might have source position tables generated during compilation
            // (e.g. RecordWriteSaveFP). Clear them for the snapshot as they are not
            // needed and read-only space expects no source positions.
            Code::clear_source_position_table_and_bytecode_offset_table(o.arrow());
        }
        Code::clear_instruction_start_for_serialization(o.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate));
        check!(
            !Code::has_source_position_table_or_bytecode_offset_table(o.arrow()),
            c"!o->has_source_position_table_or_bytecode_offset_table()"
        );
        check!(
            !Code::has_deoptimization_data_or_interpreter_data(o.arrow()),
            c"!o->has_deoptimization_data_or_interpreter_data()"
        );
        let _cmp = cmp_eq_impl_10::<JSDispatchHandleAliasTag, u32>(
            Code::js_dispatch_handle(o.arrow()),
            NULL_JS_DISPATCH_HANDLE,
        );
        rt::check!(_cmp, v8_fatal, c"o->js_dispatch_handle() == kNullJSDispatchHandle");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySegmentForSerialization {
    pub page: *const ReadOnlyPage,
    pub segment_start: usize,
    pub segment_size: usize,
    pub segment_offset: usize,
    /// The (mutated) off-heap copy of the on-heap segment.
    pub contents: UniquePtrArray_2<[u8; 0], *mut u8>,
    /// The relocation table.
    pub tagged_slots: BitSet,
}

impl ReadOnlySegmentForSerialization {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BitSet::destroy(&raw mut (*this).tagged_slots);
        UniquePtrArray_2::<[u8; 0], *mut u8>::destroy(&raw mut (*this).contents);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        page: *const ReadOnlyPage,
        segment_start: usize,
        segment_size: usize,
        pre_processor: *mut ObjectPreProcessor,
    ) {
        (*this).page = page;
        (*this).segment_start = segment_start;
        (*this).segment_size = segment_size;
        (*this).segment_offset = segment_start.wrapping_sub(BasePage::area_start(page as *const BasePage));
        (*this).contents = UniquePtrArray_2::<[u8; 0], *mut u8>::with_ptr(rt::operator_new_array(rt::array_size::<u8>(
            segment_size,
            0,
        )) as *mut u8);
        (*this).tagged_slots = BitSet::new(segment_size / TAGGED_SIZE as usize);
        // .. because tagged_slots records a bit for each slot:
        // Ensure incoming pointers to this page are representable.
        check_lt_3!(
            ReadOnlySpace::index_of(
                ReadOnlyHeap::read_only_space(Isolate::read_only_heap(isolate)),
                page as *const BasePage
            ),
            1 << EncodedTagged::PAGE_INDEX_BITS,
            c"isolate->read_only_heap()->read_only_space()->IndexOf(page) < 1UL << ro::EncodedTagged::kPageIndexBits"
        );
        mem_copy((*this).contents.get() as *mut rt::c_void, segment_start as *mut rt::c_void, segment_size);
        Self::pre_process_segment(this, pre_processor);
        if !true {
            Self::encode_tagged_slots(this, isolate);
        }
    }

    #[inline]
    pub unsafe fn pre_process_segment(this: *mut Self, pre_processor: *mut ObjectPreProcessor) {
        // Iterate the RO page and the contents copy in lockstep, preprocessing
        // objects as we go along.
        //
        // See also ObjectSerializer::output_raw_data.
        let segment_end = (*this).segment_start.wrapping_add((*this).segment_size);
        rt::local!(
            it = ReadOnlyPageObjectIterator::construct_with_current_addr(
                (*this).page,
                (*this).segment_start,
                SkipFreeSpaceOrFiller::Yes
            )
        );
        let mut o = ReadOnlyPageObjectIterator::next(it);
        while !o.is_null() {
            if o.address() >= segment_end {
                break;
            }
            let o_offset = o.base.ptr().wrapping_sub((*this).segment_start);
            let o_dst = ((*this).contents.get() as usize).wrapping_add(o_offset);
            ObjectPreProcessor::pre_process_if_needed(
                pre_processor,
                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(o_dst)),
            );
            o = ReadOnlyPageObjectIterator::next(it);
        }
    }
}

impl rt::Destroy for ReadOnlySegmentForSerialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySegmentForSerialization) { ReadOnlySegmentForSerialization::destroy(this) }
}

pub unsafe fn encode(isolate: *mut Isolate, o: TaggedHeapObject) -> EncodedTagged {
    let o_address = o.address();
    let chunk = BasePage::from_address_isolate(isolate, o_address);
    let ro_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap(isolate));
    let index = ReadOnlySpace::index_of(ro_space, chunk) as i32;
    let offset = BasePage::offset(chunk, o_address) as u32;
    EncodedTagged::new(index as u32, offset / TAGGED_SIZE as u32)
}

/// If relocations are needed, this class
/// - encodes all tagged slots s.t. valid pointers can be reconstructed during
///   deserialization, and
/// - records the location of all tagged slots in a table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeRelocationsVisitor {
    pub base: ObjectVisitor,
    pub isolate: *mut Isolate,
    pub segment: *mut ReadOnlySegmentForSerialization,
}

impl EncodeRelocationsVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectVisitor::destroy(this as *mut ObjectVisitor); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, segment: *mut ReadOnlySegmentForSerialization) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), isolate, segment };
        this.base.vptr = rt::table!(ENCODE_RELOCATIONS_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers_compressed_maybe_object_slot(
            this,
            host,
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            Self::process_slot(this, slot);
            SlotBase::<CompressedMaybeObjectSlot, u32, 4>::post_inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot.base, 0);
        }
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        Self::process_slot(this, HeapObject::raw_maybe_weak_field(host.arrow(), offset_of!(HeapObject, map) as i32));
    }

    /// Sanity-checks:
    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        // RO space contains only builtin Code objects.
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, p1: Tagged<InstructionStream>, p2: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, p1: Tagged<InstructionStream>, p2: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, p1: Tagged<InstructionStream>, p2: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, p1: Tagged<InstructionStream>, p2: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_off_heap_target(this: *mut Self, p1: Tagged<InstructionStream>, p2: *mut RelocInfo) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, p1: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline]
    pub unsafe fn process_slot(this: *mut Self, slot: CompressedMaybeObjectSlot) {
        let o = slot.deref();
        if !o.base.is_strong_or_weak_weak() {
            // Smis don't need relocation.
            return;
        }
        let slot_offset = Self::segment_offset_of(this, slot);
        // Encode:
        let mut encoded = encode((*this).isolate, o.base.get_heap_object_weak());
        rt::memcpy_inline(
            (*(*this).segment).contents.get().offset(slot_offset as isize) as *mut rt::c_void,
            &raw mut encoded as *const rt::c_void,
            EncodedTagged::SIZE as usize,
        );
        // Record:
        BitSet::set(&raw mut (*(*this).segment).tagged_slots, Self::as_slot(slot_offset));
    }

    #[inline]
    pub unsafe fn segment_offset_of(this: *const Self, slot: CompressedMaybeObjectSlot) -> i32 {
        let addr = slot.base.address();
        addr.wrapping_sub((*(*this).segment).segment_start) as i32
    }

    #[inline]
    pub unsafe fn as_slot(byte_offset: i32) -> i32 { byte_offset / TAGGED_SIZE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeRelocationsVisitorVtable {
    pub destroy: unsafe fn(*mut EncodeRelocationsVisitor),
    pub delete: unsafe fn(*mut EncodeRelocationsVisitor),
    pub visit_pointers: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut EncodeRelocationsVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut EncodeRelocationsVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut EncodeRelocationsVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut EncodeRelocationsVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut EncodeRelocationsVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut EncodeRelocationsVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut EncodeRelocationsVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut EncodeRelocationsVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut EncodeRelocationsVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut EncodeRelocationsVisitor, usize),
}

pub static ENCODE_RELOCATIONS_VISITOR_VTABLE: rt::Const<(rt::VTable<EncodeRelocationsVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EncodeRelocationsVisitorVtable {
            destroy: EncodeRelocationsVisitor::destroy,
            delete: |p0| unsafe {
                EncodeRelocationsVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                EncodeRelocationsVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                EncodeRelocationsVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_custom_weak_pointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_external_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_internal_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_off_heap_target(p0, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                EncodeRelocationsVisitor::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe { EncodeRelocationsVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl ReadOnlySegmentForSerialization {
    pub unsafe fn encode_tagged_slots(this: *mut Self, isolate: *mut Isolate) {
        let mut v = EncodeRelocationsVisitor::new(isolate, this);
        let segment_end = (*this).segment_start.wrapping_add((*this).segment_size);
        rt::local!(
            it = ReadOnlyPageObjectIterator::construct_with_current_addr(
                (*this).page,
                (*this).segment_start,
                SkipFreeSpaceOrFiller::No
            )
        );
        let mut o = ReadOnlyPageObjectIterator::next(it);
        while !o.is_null() {
            if o.address() >= segment_end {
                break;
            }
            visit_object(isolate, o, &raw mut v as *mut ObjectVisitor);
            o = ReadOnlyPageObjectIterator::next(it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageSerializer {
    pub isolate: *mut Isolate,
    pub sink: *mut SnapshotByteSink,
    pub pre_processor: ObjectPreProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmappedBody {
    pub start: usize,
    pub size: i32,
}

impl ReadOnlyHeapImageSerializer {
    #[inline]
    pub unsafe fn serialize(isolate: *mut Isolate, sink: *mut SnapshotByteSink) {
        {
            rt::local!(t = Self::construct(isolate, sink));
            Self::serialize_impl(t);
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, sink: *mut SnapshotByteSink) {
        (*this).isolate = isolate;
        (*this).sink = sink;
        ObjectPreProcessor::construct(&raw mut (*this).pre_processor, isolate);
    }

    #[inline]
    pub unsafe fn serialize_impl(this: *mut Self) {
        let ro_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap((*this).isolate));
        // Allocate all pages first s.t. the deserializer can easily handle forward
        // references (e.g.: an object on page i points at an object on page i+1).
        let range = ReadOnlySpace::pages(ro_space);
        let mut begin = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin(range);
        let end = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end(range);
        while !eq_wrap_iter_wrap_iter::<*mut ReadOnlyPage>(begin, end) {
            let page = *begin.deref() as *const ReadOnlyPage;
            Self::emit_allocate_page(this, page);
            __wrap_iter::<*const *mut ReadOnlyPage>::inc(&raw mut begin);
        }
        // Now write the page contents.
        let range_2 = ReadOnlySpace::pages(ro_space);
        let mut begin_2 = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin(range_2);
        let end_2 = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end(range_2);
        while !eq_wrap_iter_wrap_iter::<*mut ReadOnlyPage>(begin_2, end_2) {
            let page = *begin_2.deref() as *const ReadOnlyPage;
            Self::serialize_page(this, page);
            __wrap_iter::<*const *mut ReadOnlyPage>::inc(&raw mut begin_2);
        }
        Self::emit_read_only_roots_table(this);
        SnapshotByteSink::put((*this).sink, Bytecode::FinalizeReadOnlySpace as u8, c"space end".as_ptr());
        SnapshotByteSink::put_uint30(
            (*this).sink,
            Isolate::next_unique_sfi_id((*this).isolate),
            c"shared function info ID".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn index_of(this: *mut Self, page: *const ReadOnlyPage) -> u32 {
        let ro_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap((*this).isolate));
        ReadOnlySpace::index_of(ro_space, page as *const BasePage) as u32
    }

    #[inline]
    pub unsafe fn emit_allocate_page(this: *mut Self, page: *const ReadOnlyPage) {
        SnapshotByteSink::put((*this).sink, Bytecode::AllocatePageAt as u8, c"fixed page begin".as_ptr());
        SnapshotByteSink::put_uint30((*this).sink, Self::index_of(this, page), c"page index".as_ptr());
        SnapshotByteSink::put_uint30(
            (*this).sink,
            BasePage::high_water_mark(page as *const BasePage)
                .wrapping_sub(BasePage::area_start(page as *const BasePage)) as u32,
            c"area size in bytes".as_ptr(),
        );
        let page_addr = BasePage::chunk_address(page as *const BasePage);
        SnapshotByteSink::put_uint32(
            (*this).sink,
            V8HeapCompressionScheme::compress_any(page_addr),
            c"page start offset".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn get_unmapped_body(obj: TaggedHeapObject) -> optional<UnmappedBody> {
        // We must check for WasmNull before any of the other try_cast<...> below
        // attempt to load obj's instance type.
        let mut wasm_null = <Tagged<WasmNull>>::new();
        if try_cast::<TaggedHeapObject, Tagged<WasmNull>, WasmNull, HeapObject, (), (), (), (), (), (), false>(
            obj,
            &raw mut wasm_null,
        ) {
            return optional::from_v(UnmappedBody { start: wasm_null.base.address(), size: WasmNull::SIZE });
        }
        let mut free_space = <Tagged<FreeSpace>>::new();
        if try_cast::<TaggedHeapObject, Tagged<FreeSpace>, FreeSpace, HeapObject, (), (), (), (), (), (), false>(
            obj,
            &raw mut free_space,
        ) {
            return optional::from_v(UnmappedBody {
                start: free_space.base.address().wrapping_add(size_of::<FreeSpace>()),
                size: FreeSpace::size(free_space.arrow()).wrapping_sub(size_of::<FreeSpace>() as i32),
            });
        }
        let mut hole = <Tagged<Hole>>::new();
        if try_cast::<TaggedHeapObject, Tagged<Hole>, Hole, HeapObject, (), (), (), (), (), (), false>(
            obj,
            &raw mut hole,
        ) {
            return optional::from_v(UnmappedBody {
                start: hole.base.address().wrapping_add(size_of::<HeapObject>()),
                size: (size_of::<Hole>() - size_of::<HeapObject>()) as i32,
            });
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn serialize_page(this: *mut Self, page: *const ReadOnlyPage) {
        let mut pos = BasePage::area_start(page as *const BasePage);
        if V8_FLAGS.trace_serializer.to_bool() {
            print_f(
                c"[ro serializer] Serializing page %p -> %p\n".as_ptr(),
                rt::va!(
                    BasePage::area_start(page as *const BasePage) as *mut i8,
                    BasePage::high_water_mark(page as *const BasePage) as *mut i8
                ),
            );
        }
        rt::local!(it = ReadOnlyPageObjectIterator::construct(page, SkipFreeSpaceOrFiller::No));
        loop {
            let obj = ReadOnlyPageObjectIterator::next(it);
            if obj.is_null() || HeapObject::address(obj.arrow()) == BasePage::high_water_mark(page as *const BasePage) {
                // We have either reached the end of the allocated part of the page,
                // either by exhausting the iterator, or by hitting the high water mark
                // filler.

                if obj.is_null() {
                    // If we reached the end of the page by exhausting the iterator, we
                    // didn't see a page-ending filler, so our last object must have
                    // exactly fit the end of the page.
                    check_eq_3!(
                        BasePage::high_water_mark(page as *const BasePage),
                        BasePage::area_end(page as *const BasePage),
                        c"page->HighWaterMark() == page->area_end()"
                    );
                } else {
                    // Otherwise, this must be a filler which reaches the end of the page.
                    check!(is_free_space_or_filler(obj), c"IsFreeSpaceOrFiller(obj)");
                    check_eq_3!(
                        HeapObject::address(obj.arrow()).wrapping_add(HeapObject::size(obj.arrow()) as usize),
                        BasePage::area_end(page as *const BasePage),
                        c"obj->address() + obj->Size() == page->area_end()"
                    );
                }
                // Either way, do the remaining serialization up to the water mark.
                let segment_size = BasePage::high_water_mark(page as *const BasePage).wrapping_sub(pos) as isize;
                if segment_size > 0 {
                    rt::object!(
                        segment = ReadOnlySegmentForSerialization::construct(
                            (*this).isolate,
                            page,
                            pos,
                            segment_size as usize,
                            &raw mut (*this).pre_processor
                        )
                    );
                    Self::emit_segment(this, segment);
                }
                return;
            }
            // Otherwise, continue iterating until we see a section we want to skip.
            // Some objects (e.g. FreeSpace) won't care about their body contents, so
            // we don't want to serialize them.
            let mut unmapped_body = Self::get_unmapped_body(obj);
            if !optional::<UnmappedBody>::to_bool_2(&raw const unmapped_body) {
                continue;
            }
            if (*optional::<UnmappedBody>::arrow_mut(&raw mut unmapped_body)).size == 0 {
                continue;
            }
            // Serialize a segment from the current pos, up to the start of the
            // unmapped body.
            let segment_size =
                (*optional::<UnmappedBody>::arrow_mut(&raw mut unmapped_body)).start.wrapping_sub(pos) as isize;
            if segment_size > 0 {
                rt::object!(
                    segment = ReadOnlySegmentForSerialization::construct(
                        (*this).isolate,
                        page,
                        pos,
                        segment_size as usize,
                        &raw mut (*this).pre_processor
                    )
                );
                Self::emit_segment(this, segment);
            }
            if V8_FLAGS.trace_serializer.to_bool() {
                print_f(
                    c"[ro serializer] * Skipping %p -> %p because of ".as_ptr(),
                    rt::va!(
                        (pos as *mut i8).offset(segment_size),
                        (pos as *mut i8)
                            .offset(segment_size)
                            .offset((*optional::<UnmappedBody>::arrow_mut(&raw mut unmapped_body)).size as isize)
                    ),
                );
                short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(obj.base, *stdout.p());
                print_f(c"\n".as_ptr(), rt::va!());
            }
            pos = pos.wrapping_add(
                segment_size.wrapping_add((*optional::<UnmappedBody>::arrow_mut(&raw mut unmapped_body)).size as isize)
                    as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_segment(this: *mut Self, segment: *const ReadOnlySegmentForSerialization) {
        if (*segment).segment_size == 0 {
            return;
        }
        if V8_FLAGS.trace_serializer.to_bool() {
            print_f(
                c"[ro serializer] * Serializing segment %p -> %p\n".as_ptr(),
                rt::va!(
                    (*segment).segment_start as *mut i8,
                    ((*segment).segment_start as *mut i8).add((*segment).segment_size)
                ),
            );
        }
        SnapshotByteSink::put((*this).sink, Bytecode::Segment as u8, c"segment begin".as_ptr());
        SnapshotByteSink::put_uint30((*this).sink, Self::index_of(this, (*segment).page), c"page index".as_ptr());
        SnapshotByteSink::put_uint30((*this).sink, (*segment).segment_offset as u32, c"segment start offset".as_ptr());
        SnapshotByteSink::put_uint30((*this).sink, (*segment).segment_size as u32, c"segment byte size".as_ptr());
        SnapshotByteSink::put_raw(
            (*this).sink,
            (*segment).contents.get(),
            (*segment).segment_size as i32 as usize,
            c"page".as_ptr(),
        );
        if !true {
            SnapshotByteSink::put((*this).sink, Bytecode::RelocateSegment as u8, c"relocate segment".as_ptr());
            SnapshotByteSink::put_raw(
                (*this).sink,
                BitSet::data(&raw const (*segment).tagged_slots),
                BitSet::size_in_bytes(&raw const (*segment).tagged_slots) as i32 as usize,
                c"tagged_slots".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn emit_read_only_roots_table(this: *mut Self) {
        SnapshotByteSink::put((*this).sink, Bytecode::ReadOnlyRootsTable as u8, c"read only roots table".as_ptr());
        if !true {
            let roots = ReadOnlyRoots::from_isolate((*this).isolate);
            for i in 0..ReadOnlyRoots::ENTRIES_COUNT {
                let rudi = RootIndex::from_raw(i as u16);
                let rudolf = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(roots.object_at(rudi));
                let encoded = encode((*this).isolate, rudolf);
                SnapshotByteSink::put_uint32(
                    (*this).sink,
                    EncodedTagged::to_uint32(&raw const encoded),
                    c"read only roots entry".as_ptr(),
                );
            }
        }
    }
}

impl ReadOnlySerializer {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, flags: Flags<u32, u32, u32>) {
        RootsSerializer::construct(this as *mut RootsSerializer, isolate, flags, RootIndex::FIRST_READ_ONLY_ROOT);
        *(this as *mut *const rt::Table) = rt::table!(READ_ONLY_SERIALIZER_VTABLE);
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(READ_ONLY_SERIALIZER_VTABLE);
        Serializer::output_statistics(this as *mut Serializer, c"ReadOnlySerializer".as_ptr());
        RootsSerializer::destroy(this as *mut RootsSerializer);
    }

    /// Serializes the entire ReadOnlySpace as well as the ReadOnlyRoots table.
    pub unsafe fn serialize(this: *mut Self) {
        ReadOnlyHeapImageSerializer::serialize(
            Serializer::isolate(this as *const Serializer),
            &raw mut (*this).base.base.sink,
        );
        rt::local!(
            it = ReadOnlyHeapObjectIterator::construct(Isolate::read_only_heap(Serializer::isolate(
                this as *const Serializer
            )))
        );
        let mut o = ReadOnlyHeapObjectIterator::next(it);
        while !o.is_null() {
            'next: {
                if is_inaccessible(o) {
                    break 'next;
                }
                RootsSerializer::check_rehashability(this as *mut RootsSerializer, o);
                if V8_FLAGS.serialization_statistics.to_bool() {
                    Serializer::count_allocation(
                        this as *mut Serializer,
                        HeapObject::map(o.arrow()),
                        HeapObject::size(o.arrow()),
                        SnapshotSpace::ReadOnlyHeap,
                    );
                }
            }
            o = ReadOnlyHeapObjectIterator::next(it);
        }
        Serializer::pad(this as *mut Serializer, 0);
    }
}
