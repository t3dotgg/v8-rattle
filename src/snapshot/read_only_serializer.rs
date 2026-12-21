// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-serializer.cc, src/snapshot/read-only-serializer.h

use std::ptr;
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
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::optional::optional_3;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_lt, cmp_eq_impl_6, unreachable, v8_fatal};
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{NULL_JS_DISPATCH_HANDLE, TAGGED_SIZE, TrustedPointerMode};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::read_only_heap::{ReadOnlyHeapObjectIterator, ReadOnlyPageObjectIterator, SkipFreeSpaceOrFiller};
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::visit_object::visit_object;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{CastTraitsImpl, cast, trusted_cast, try_cast};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{CastTraitsFreeSpace, HeapObject, is_free_space_or_filler};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{
    is_accessor_info, is_code, is_function_template_info, is_interceptor_info, is_js_external_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_objects::{EXTERNAL_OBJECT_VALUE_TAG_RANGE, JSExternalObject};
use crate::src::objects::objects::{CastTraitsHole, CastTraitsWasmNull, Object};
use crate::src::objects::oddball_predicates::is_inaccessible;
use crate::src::objects::slots::{ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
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
use crate::src::utils::utils::printf;
use crate::src::wasm::wasm_objects::WasmNull;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_i32_i32, src::copies::base::macros::is_aligned_usize_i32};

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

rt::derives!(ReadOnlySerializer, base: RootsSerializer);

impl ReadOnlySerializer {
    #[inline]
    pub unsafe fn serialize_object_impl(&self, o: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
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
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const ReadOnlySerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut ReadOnlySerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut ReadOnlySerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for ReadOnlySerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySerializer) { ReadOnlySerializer::destroy(&*this) }
}

pub static READ_ONLY_SERIALIZER_VTABLE: rt::Const<(rt::VTable<ReadOnlySerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ReadOnlySerializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootsSerializer).visit_root_pointers(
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
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootsSerializer).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_deferred_object(rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                (*p0).serialize_object_impl(rt::same_bytes(p1), SerializerDeserializerSlotType::from_raw(p2))
            },
            must_be_deferred: |p0, p1| unsafe { Ptr::new(p0 as *mut Serializer).must_be_deferred(rt::same_bytes(p1)) },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_sliced_strings_as_sequential_strings()
            },
            serialize_read_only_pointers_as_raw_data: |p0| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_read_only_pointers_as_raw_data()
            },
            trusted_serializer: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Serializer).trusted_serializer_mut();
                p_.raw()
            },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
            },
        },
    },));

/// Preprocess an object to prepare it for serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreProcessor {
    pub isolate: Ptr<Isolate>,
    pub extref_encoder: ExternalReferenceEncoder,
}

impl ObjectPreProcessor {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.extref_encoder.construct(isolate);
    }

    #[inline]
    pub unsafe fn pre_process_if_needed(&self, o: TaggedHeapObject) {
        let itype = o.map().instance_type();
        if is_accessor_info(itype) {
            self.pre_process_accessor_info(cast::<AccessorInfo, HeapObject, _, _>(o));
            return;
        }
        if is_interceptor_info(itype) {
            self.pre_process_interceptor_info(cast::<InterceptorInfo, HeapObject, _, _>(o));
            return;
        }
        if is_js_external_object(itype) {
            self.pre_process_js_external_object(cast::<JSExternalObject, HeapObject, _, _>(o));
            return;
        }
        if is_function_template_info(itype) {
            self.pre_process_function_template_info(cast::<FunctionTemplateInfo, HeapObject, _, _>(o));
            return;
        }
        if is_code(itype) {
            self.pre_process_code(trusted_cast::<Code, HeapObject, _, _>(o));
            return;
        }
        // If we reach here, no preprocessing is needed for this object.
    }

    #[inline]
    pub unsafe fn encode_external_pointer_slot(&self, slot: ExternalPointerSlot) {
        let value = slot.load(IsolateForSandbox::from_isolate(self.isolate));
        self.encode_external_pointer_slot_with_value(slot, value);
    }

    #[inline]
    pub unsafe fn encode_external_pointer_slot_with_value(&self, slot: ExternalPointerSlot, value: usize) {
        // Note it's possible that `value != slot.load(...)`, e.g. after
        // AccessorInfo::remove_callback_redirection_for_serialization() and other
        // similar functions.
        let encoder_value = self.extref_encoder.encode(value);
        // DCHECK_LT(encoder_value.index(), 1UL << ro::EncodedExternalReference::INDEX_BITS);
        // DCHECK(slot.ExactTagIsKnown());
        let encoded =
            EncodedExternalReference::new(slot.exact_tag(), encoder_value.is_from_api(), encoder_value.index());
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = DisallowGarbageCollection::new();
        slot.replace_content_with_index_for_serialization(no_gc, encoded.to_uint32());
    }

    #[inline]
    pub unsafe fn encode_external_pointer_slot_with_tag_range(&self, slot: ExternalPointerSlot) {
        let value = slot.load(IsolateForSandbox::from_isolate(self.isolate));
        let tag = slot.load_tag(IsolateForSandbox::from_isolate(self.isolate));
        let encoder_value = self.extref_encoder.encode(value);
        // DCHECK_LT(encoder_value.index(), 1UL << ro::EncodedExternalReference::INDEX_BITS);
        let encoded = EncodedExternalReference::new(tag, encoder_value.is_from_api(), encoder_value.index());
        let no_gc = DisallowGarbageCollection::new();
        slot.replace_content_with_index_for_serialization(no_gc, encoded.to_uint32());
    }

    #[inline]
    pub unsafe fn pre_process_accessor_info(&self, o: Tagged<AccessorInfo>) {
        self.encode_external_pointer_slot_with_value(
            o.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
            o.getter(IsolateForSandbox::from_isolate(self.isolate)),
        ); // Pass the non-redirected value.
        self.encode_external_pointer_slot(o.raw_external_pointer_field(
            offset_of!(AccessorInfo, setter) as i32,
            CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
        ));
    }

    #[inline]
    pub unsafe fn pre_process_interceptor_info(&self, o: Tagged<InterceptorInfo>) {
        let is_named = o.is_named();
        if is_named {
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
                o.named_getter(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
                o.named_setter(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
                o.named_query(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
                o.named_descriptor(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
                o.named_deleter(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
                o.named_enumerator(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
                o.named_definer(IsolateForSandbox::from_isolate(self.isolate)),
            );
        } else {
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
                o.indexed_getter(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
                o.indexed_setter(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
                o.indexed_query(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
                o.indexed_descriptor(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
                o.indexed_deleter(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
                o.indexed_enumerator(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
                o.indexed_definer(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
                o.indexed_index_of(IsolateForSandbox::from_isolate(self.isolate)),
            );
            self.encode_external_pointer_slot_with_value(
                o.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
                o.indexed_iterable_to_list(IsolateForSandbox::from_isolate(self.isolate)),
            );
        }
    }

    #[inline]
    pub unsafe fn pre_process_js_external_object(&self, o: Tagged<JSExternalObject>) {
        let value_slot = ExternalPointerSlot::with_tag_range(o.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE);
        self.encode_external_pointer_slot_with_tag_range(value_slot);
    }

    #[inline]
    pub unsafe fn pre_process_function_template_info(&self, o: Tagged<FunctionTemplateInfo>) {
        self.encode_external_pointer_slot_with_value(
            ExternalPointerSlot::from_58_58(o.callback.p()),
            o.callback(IsolateForSandbox::from_isolate(self.isolate)),
        ); // Pass the non-redirected value.
    }

    #[inline]
    pub unsafe fn pre_process_code(&self, o: Tagged<Code>) {
        // Clear disabled builtin flag to make snapshot state predictable.
        if o.is_builtin() {
            o.set_is_disabled_builtin(false);
            // Builtins might have source position tables generated during compilation
            // (e.g. RecordWriteSaveFP). Clear them for the snapshot as they are not
            // needed and read-only space expects no source positions.
            o.clear_source_position_table_and_bytecode_offset_table();
        }
        o.clear_instruction_start_for_serialization(IsolateForSandbox::from_isolate(self.isolate));
        check!(
            !o.has_source_position_table_or_bytecode_offset_table(),
            c"!o->has_source_position_table_or_bytecode_offset_table()"
        );
        check!(!o.has_deoptimization_data_or_interpreter_data(), c"!o->has_deoptimization_data_or_interpreter_data()");
        let _cmp = cmp_eq_impl_6(o.js_dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
        rt::check!(_cmp, v8_fatal, c"o->js_dispatch_handle() == kNullJSDispatchHandle");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySegmentForSerialization {
    pub page: Ptr<ReadOnlyPage>,
    pub segment_start: usize,
    pub segment_size: usize,
    pub segment_offset: usize,
    /// The (mutated) off-heap copy of the on-heap segment.
    pub contents: UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
    /// The relocation table.
    pub tagged_slots: BitSet,
}

impl ReadOnlySegmentForSerialization {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.tagged_slots.destroy();
        self.contents.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        page: Ptr<ReadOnlyPage>,
        segment_start: usize,
        segment_size: usize,
        pre_processor: Ptr<ObjectPreProcessor>,
    ) {
        self.m().page = page;
        self.m().segment_start = segment_start;
        self.m().segment_size = segment_size;
        self.m().segment_offset = segment_start.wrapping_sub(page.area_start());
        self.m().contents = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
            rt::operator_new_array(rt::array_size::<u8>(segment_size, 0)).cast(),
        );
        self.m().tagged_slots = BitSet::new(segment_size / TAGGED_SIZE as usize);
        // .. because tagged_slots records a bit for each slot:
        rt::dcheck!(is_aligned_usize_i32(segment_size, TAGGED_SIZE));
        // Ensure incoming pointers to this page are representable.
        check_lt!(
            isolate.read_only_heap().read_only_space().index_of(page.cast()),
            1 << EncodedTagged::PAGE_INDEX_BITS,
            c"isolate->read_only_heap()->read_only_space()->IndexOf(page) < 1UL << ro::EncodedTagged::kPageIndexBits"
        );
        mem_copy(self.contents.get().cast(), Ptr::new(segment_start as *mut rt::c_void), segment_size);
        self.pre_process_segment(pre_processor);
        if !true {
            self.encode_tagged_slots(isolate);
        }
    }

    #[inline]
    pub unsafe fn pre_process_segment(&self, pre_processor: Ptr<ObjectPreProcessor>) {
        // Iterate the RO page and the contents copy in lockstep, preprocessing
        // objects as we go along.
        //
        // See also ObjectSerializer::output_raw_data.
        rt::dcheck!(self.segment_start >= BasePage::area_start(&*self.page));
        let segment_end = self.segment_start.wrapping_add(self.segment_size);
        rt::local!(
            it = ReadOnlyPageObjectIterator::construct_with_current_addr(
                self.page,
                self.segment_start,
                SkipFreeSpaceOrFiller::Yes
            )
        );
        let mut o = it.next();
        while !o.is_null() {
            if o.address() >= segment_end {
                break;
            }
            let o_offset = o.base.ptr().wrapping_sub(self.segment_start);
            let o_dst = (self.contents.get().raw() as usize).wrapping_add(o_offset);
            pre_processor.pre_process_if_needed(cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(o_dst)));
            o = it.next();
        }
    }
}

impl rt::Destroy for ReadOnlySegmentForSerialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySegmentForSerialization) { ReadOnlySegmentForSerialization::destroy(&*this) }
}

pub unsafe fn encode(isolate: Ptr<Isolate>, o: TaggedHeapObject) -> EncodedTagged {
    let o_address = o.address();
    let chunk = BasePage::from_address_isolate(isolate, o_address);
    let ro_space = isolate.read_only_heap().read_only_space();
    let index = ro_space.index_of(chunk) as i32;
    let offset = (*chunk).offset(o_address) as u32;
    // DCHECK(is_aligned(offset, TAGGED_SIZE));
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
    pub isolate: Ptr<Isolate>,
    pub segment: Ptr<ReadOnlySegmentForSerialization>,
}

rt::derives!(EncodeRelocationsVisitor, base: ObjectVisitor);

impl EncodeRelocationsVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, segment: Ptr<ReadOnlySegmentForSerialization>) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), isolate, segment };
        this.vptr = Ptr::new(rt::table!(ENCODE_RELOCATIONS_VISITOR_VTABLE));
        rt::dcheck!(!true);
        this
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers_compressed_maybe_object_slot(
            host,
            CompressedMaybeObjectSlot::from_slot_base(start.base),
            CompressedMaybeObjectSlot::from_slot_base(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let slot = start;
        while slot.lt(end.base) {
            self.process_slot(slot);
            slot.post_inc::<{ SLOT_DATA_SIZE_U32 }>(0);
        }
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        self.process_slot(host.raw_maybe_weak_field(offset_of!(HeapObject, map) as i32));
    }

    /// Sanity-checks:
    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        // RO space contains only builtin Code objects.
        // DCHECK(!host->has_instruction_stream());
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, p1: Tagged<InstructionStream>, p2: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, p1: Tagged<InstructionStream>, p2: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_external_reference(&self, p1: Tagged<InstructionStream>, p2: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_internal_reference(&self, p1: Tagged<InstructionStream>, p2: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_off_heap_target(&self, p1: Tagged<InstructionStream>, p2: Ptr<RelocInfo>) { unreachable!() }

    #[inline]
    pub unsafe fn visit_external_pointer(&self, p1: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline]
    pub unsafe fn process_slot(&self, slot: CompressedMaybeObjectSlot) {
        let o = slot.deref();
        if !o.is_strong_or_weak() {
            // Smis don't need relocation.
            return;
        }
        // DCHECK(o.is_strong());
        let slot_offset = self.segment_offset_of(slot);
        rt::dcheck!(is_aligned_i32_i32(slot_offset, TAGGED_SIZE));
        // Encode:
        let mut encoded = encode(self.isolate, o.get_heap_object_weak());
        rt::memcpy_inline(
            self.segment.contents.get().offset(slot_offset as isize).cast::<rt::c_void>(),
            encoded.p().cast::<rt::c_void>(),
            EncodedTagged::SIZE as usize,
        );
        // Record:
        self.segment.tagged_slots.set(Self::as_slot(slot_offset));
    }

    #[inline]
    pub unsafe fn segment_offset_of(&self, slot: CompressedMaybeObjectSlot) -> i32 {
        let addr = slot.address();
        // DCHECK_GE(addr, segment->segment_start);
        // DCHECK_LT(addr, segment->segment_start + segment->segment_size);
        addr.wrapping_sub(self.segment.segment_start) as i32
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
        type_info: ptr::null(),
        slots: EncodeRelocationsVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                (*p0).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                (*p0).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                (*p0).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

impl ReadOnlySegmentForSerialization {
    pub unsafe fn encode_tagged_slots(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(!true);
        let mut v = EncodeRelocationsVisitor::new(isolate, self.p());
        rt::dcheck!(self.segment_start >= BasePage::area_start(&*self.page));
        let segment_end = self.segment_start.wrapping_add(self.segment_size);
        rt::local!(
            it = ReadOnlyPageObjectIterator::construct_with_current_addr(
                self.page,
                self.segment_start,
                SkipFreeSpaceOrFiller::No
            )
        );
        let mut o = it.next();
        while !o.is_null() {
            if o.address() >= segment_end {
                break;
            }
            visit_object(isolate, o, v.p().cast());
            o = it.next();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageSerializer {
    pub isolate: Ptr<Isolate>,
    pub sink: Ptr<SnapshotByteSink>,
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
    pub unsafe fn serialize(isolate: Ptr<Isolate>, sink: Ptr<SnapshotByteSink>) {
        rt::local!(t = Self::construct(isolate, sink));
        t.serialize_impl();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, sink: Ptr<SnapshotByteSink>) {
        self.m().isolate = isolate;
        self.m().sink = sink;
        self.pre_processor.construct(isolate);
    }

    #[inline]
    pub unsafe fn serialize_impl(&self) {
        rt::dcheck!(self.sink.position() == 0);
        let ro_space = self.isolate.read_only_heap().read_only_space();
        // Allocate all pages first s.t. the deserializer can easily handle forward
        // references (e.g.: an object on page i points at an object on page i+1).
        let range = ro_space.pages();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            let page = *begin.deref();
            self.emit_allocate_page(page);
            begin.inc();
        }
        // Now write the page contents.
        let range_2 = ro_space.pages();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while !eq_wrap_iter(begin_2, end_2) {
            let page = *begin_2.deref();
            self.serialize_page(page);
            begin_2.inc();
        }
        self.emit_read_only_roots_table();
        self.sink.put(Bytecode::FinalizeReadOnlySpace as u8, c"space end".p());
        self.sink.put_uint30(self.isolate.next_unique_sfi_id(), c"shared function info ID".p());
    }

    #[inline]
    pub unsafe fn index_of(&self, page: Ptr<ReadOnlyPage>) -> u32 {
        let ro_space = self.isolate.read_only_heap().read_only_space();
        ro_space.index_of(page.cast()) as u32
    }

    #[inline]
    pub unsafe fn emit_allocate_page(&self, page: Ptr<ReadOnlyPage>) {
        self.sink.put(Bytecode::AllocatePageAt as u8, c"fixed page begin".p());
        self.sink.put_uint30(self.index_of(page), c"page index".p());
        self.sink.put_uint30(page.high_water_mark().wrapping_sub(page.area_start()) as u32, c"area size in bytes".p());
        let page_addr = page.chunk_address();
        self.sink.put_uint32(V8HeapCompressionScheme::compress_any(page_addr), c"page start offset".p());
    }

    #[inline]
    pub unsafe fn get_unmapped_body(obj: TaggedHeapObject) -> optional_3<UnmappedBody> {
        // We must check for WasmNull before any of the other try_cast<...> below
        // attempt to load obj's instance type.
        let mut wasm_null = <Tagged<WasmNull>>::new();
        if try_cast::<
            WasmNull,
            HeapObject,
            _,
            _,
            CastTraitsImpl<WasmNull>,
            CastTraitsWasmNull,
            (),
            _,
            CastTraitsWasmNull,
            (),
            _,
            _,
            _,
            _,
        >(obj, wasm_null.p())
        {
            return optional_3::from_value(UnmappedBody { start: wasm_null.base.address(), size: WasmNull::SIZE });
        }
        let mut free_space = <Tagged<FreeSpace>>::new();
        if try_cast::<
            FreeSpace,
            HeapObject,
            _,
            _,
            CastTraitsImpl<FreeSpace>,
            CastTraitsFreeSpace,
            (),
            _,
            CastTraitsFreeSpace,
            (),
            _,
            _,
            _,
            _,
        >(obj, free_space.p())
        {
            return optional_3::from_value(UnmappedBody {
                start: free_space.base.address().wrapping_add(size_of::<FreeSpace>()),
                size: free_space.size().wrapping_sub(size_of::<FreeSpace>() as i32),
            });
        }
        let mut hole = <Tagged<Hole>>::new();
        if try_cast::<Hole, HeapObject, _, _, CastTraitsImpl<Hole>, CastTraitsHole, (), _, CastTraitsHole, (), _, _, _, _>(
            obj,
            hole.p(),
        ) {
            return optional_3::from_value(UnmappedBody {
                start: hole.base.address().wrapping_add(size_of::<HeapObject>()),
                size: (size_of::<Hole>() - size_of::<HeapObject>()) as i32,
            });
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn serialize_page(&self, page: Ptr<ReadOnlyPage>) {
        let mut pos = page.area_start();
        if V8_FLAGS.trace_serializer.to_value() {
            printf(
                c"[ro serializer] Serializing page %p -> %p\n".p(),
                rt::va!(Ptr::new(page.area_start() as *mut i8), Ptr::new(page.high_water_mark() as *mut i8)),
            );
        }
        rt::local!(it = ReadOnlyPageObjectIterator::construct(page, SkipFreeSpaceOrFiller::No));
        loop {
            let obj = it.next();
            if obj.is_null() || obj.arrow().address() == page.high_water_mark() {
                // We have either reached the end of the allocated part of the page,
                // either by exhausting the iterator, or by hitting the high water mark
                // filler.

                if obj.is_null() {
                    // If we reached the end of the page by exhausting the iterator, we
                    // didn't see a page-ending filler, so our last object must have
                    // exactly fit the end of the page.
                    check_eq!(page.high_water_mark(), page.area_end(), c"page->HighWaterMark() == page->area_end()");
                } else {
                    // Otherwise, this must be a filler which reaches the end of the page.
                    check!(is_free_space_or_filler(obj), c"IsFreeSpaceOrFiller(obj)");
                    check_eq!(
                        obj.arrow().address().wrapping_add(obj.size() as usize),
                        page.area_end(),
                        c"obj->address() + obj->Size() == page->area_end()"
                    );
                }
                // Either way, do the remaining serialization up to the water mark.
                let segment_size = page.high_water_mark().wrapping_sub(pos) as isize;
                if segment_size > 0 {
                    rt::object!(
                        segment = ReadOnlySegmentForSerialization::construct(
                            self.isolate,
                            page,
                            pos,
                            segment_size as usize,
                            self.pre_processor.p()
                        )
                    );
                    self.emit_segment(segment);
                }
                return;
            }
            // Otherwise, continue iterating until we see a section we want to skip.
            // Some objects (e.g. FreeSpace) won't care about their body contents, so
            // we don't want to serialize them.
            let unmapped_body = Self::get_unmapped_body(obj);
            if !unmapped_body.to_bool_2() {
                continue;
            }
            if unmapped_body.arrow_mut_2().size == 0 {
                continue;
            }
            // Serialize a segment from the current pos, up to the start of the
            // unmapped body.
            let segment_size = unmapped_body.arrow_mut_2().start.wrapping_sub(pos) as isize;
            if segment_size > 0 {
                rt::object!(
                    segment = ReadOnlySegmentForSerialization::construct(
                        self.isolate,
                        page,
                        pos,
                        segment_size as usize,
                        self.pre_processor.p()
                    )
                );
                self.emit_segment(segment);
            }
            if V8_FLAGS.trace_serializer.to_value() {
                printf(
                    c"[ro serializer] * Skipping %p -> %p because of ".p(),
                    rt::va!(
                        Ptr::new(pos as *mut i8).offset(segment_size),
                        Ptr::new(pos as *mut i8).offset(segment_size).offset(unmapped_body.arrow_mut_2().size as isize)
                    ),
                );
                short_print(obj.base, *stdout.p());
                printf(c"\n".p(), rt::va!());
            }
            pos = pos.wrapping_add(segment_size.wrapping_add(unmapped_body.arrow_mut_2().size as isize) as usize);
        }
    }

    #[inline]
    pub unsafe fn emit_segment(&self, segment: Ptr<ReadOnlySegmentForSerialization>) {
        if segment.segment_size == 0 {
            return;
        }
        if V8_FLAGS.trace_serializer.to_value() {
            printf(
                c"[ro serializer] * Serializing segment %p -> %p\n".p(),
                rt::va!(
                    Ptr::new(segment.segment_start as *mut i8),
                    Ptr::new(segment.segment_start as *mut i8).add(segment.segment_size)
                ),
            );
        }
        self.sink.put(Bytecode::Segment as u8, c"segment begin".p());
        self.sink.put_uint30(self.index_of(segment.page), c"page index".p());
        self.sink.put_uint30(segment.segment_offset as u32, c"segment start offset".p());
        self.sink.put_uint30(segment.segment_size as u32, c"segment byte size".p());
        self.sink.put_raw(segment.contents.get(), segment.segment_size as i32 as usize, c"page".p());
        if !true {
            self.sink.put(Bytecode::RelocateSegment as u8, c"relocate segment".p());
            self.sink.put_raw(
                segment.tagged_slots.data(),
                segment.tagged_slots.size_in_bytes() as i32 as usize,
                c"tagged_slots".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn emit_read_only_roots_table(&self) {
        self.sink.put(Bytecode::ReadOnlyRootsTable as u8, c"read only roots table".p());
        if !true {
            let roots = ReadOnlyRoots::from_isolate(self.isolate);
            for i in 0..ReadOnlyRoots::ENTRIES_COUNT {
                let rudi = RootIndex::from_raw(i as u16);
                let rudolf = cast::<HeapObject, Object, _, TaggedHeapObject>(roots.object_at(rudi));
                let encoded = encode(self.isolate, rudolf);
                self.sink.put_uint32(encoded.to_uint32(), c"read only roots entry".p());
            }
        }
    }
}

impl ReadOnlySerializer {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, flags: Flags<u32, u32, u32>) {
        RootsSerializer::construct(self, isolate, flags, RootIndex::FIRST_READ_ONLY_ROOT);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(READ_ONLY_SERIALIZER_VTABLE));
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(READ_ONLY_SERIALIZER_VTABLE));
        self.output_statistics(c"ReadOnlySerializer".p());
        RootsSerializer::destroy(self);
    }

    /// Serializes the entire ReadOnlySpace as well as the ReadOnlyRoots table.
    pub unsafe fn serialize(&self) {
        ReadOnlyHeapImageSerializer::serialize(self.isolate(), self.sink.p());
        rt::local!(it = ReadOnlyHeapObjectIterator::construct(self.isolate().read_only_heap()));
        let mut o = it.next();
        while !o.is_null() {
            'next: {
                if is_inaccessible(o) {
                    break 'next;
                }
                self.check_rehashability(o);
                if V8_FLAGS.serialization_statistics.to_value() {
                    self.count_allocation(o.map(), o.size(), SnapshotSpace::ReadOnlyHeap);
                }
            }
            o = it.next();
        }
        self.pad(0);
    }
}
