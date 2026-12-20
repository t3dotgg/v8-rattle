// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-serializer.cc, src/snapshot/read-only-serializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kAccessorInfoGetterTag, kAccessorInfoSetterTag,
    kApiIndexedPropertyDefinerCallbackTag, kApiIndexedPropertyDeleterCallbackTag,
    kApiIndexedPropertyDescriptorCallbackTag, kApiIndexedPropertyEnumeratorCallbackTag,
    kApiIndexedPropertyGetterCallbackTag, kApiIndexedPropertyIndexOfCallbackTag,
    kApiIndexedPropertyIterableToListCallbackTag, kApiIndexedPropertyQueryCallbackTag,
    kApiIndexedPropertySetterCallbackTag, kApiNamedPropertyDefinerCallbackTag, kApiNamedPropertyDeleterCallbackTag,
    kApiNamedPropertyDescriptorCallbackTag, kApiNamedPropertyEnumeratorCallbackTag, kApiNamedPropertyGetterCallbackTag,
    kApiNamedPropertyQueryCallbackTag, kApiNamedPropertySetterCallbackTag,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_u8_array;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_ReadOnlyPage_ptr;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{GarbageCollector, kNullJSDispatchHandle, kTaggedSize};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::logging::CmpEQImpl_1908;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::read_only_heap::{
    ReadOnlyHeap, ReadOnlyHeapObjectIterator, ReadOnlyPageObjectIterator, skip_free_space_or_filler,
};
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TrustedCast_Tagged_HeapObject, TryCast_FreeSpace_HeapObject_Tagged,
    TryCast_Hole_HeapObject_Tagged, TryCast_WasmNull_HeapObject_Tagged,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::Code;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{HeapObject, IsFreeSpaceOrFiller};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{
    IsAccessorInfo_InstanceType, IsCode_InstanceType, IsFunctionTemplateInfo_InstanceType,
    IsInterceptorInfo_InstanceType, IsJSExternalObject_InstanceType,
};
use crate::src::objects::js_objects::{JSExternalObject, kExternalObjectValueTagRange};
use crate::src::objects::map::Map;
use crate::src::objects::oddball_predicates::IsInaccessible;
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::root_index;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::read_only_serializer_deserializer::{
    BitSet, EncodedExternalReference, EncodedTagged, kAllocatePageAt, kFinalizeReadOnlySpace, kReadOnlyRootsTable,
    kSegment,
};
use crate::src::snapshot::references::snapshot_space;
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::Serializer;
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer_SlotType;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::wasm_objects::WasmNull;
use rt::offset_of;

/// Preprocess an object to prepare it for serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreProcessor {
    pub isolate_: *mut Isolate,
    pub extref_encoder_: ExternalReferenceEncoder,
}

impl ObjectPreProcessor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        ExternalReferenceEncoder::ctor(&raw mut (*this).extref_encoder_, isolate);
    }

    #[inline]
    pub unsafe fn PreProcessIfNeeded(this: *mut Self, o: Tagged_HeapObject) {
        let itype = Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow());
        if IsAccessorInfo_InstanceType(itype) {
            Self::PreProcessAccessorInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AccessorInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsInterceptorInfo_InstanceType(itype) {
            Self::PreProcessInterceptorInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsJSExternalObject_InstanceType(itype) {
            Self::PreProcessJSExternalObject(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSExternalObject>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsFunctionTemplateInfo_InstanceType(itype) {
            Self::PreProcessFunctionTemplateInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsCode_InstanceType(itype) {
            Self::PreProcessCode(this, TrustedCast_Tagged_HeapObject::<Code>(o, SourceLocation::CurrentIfDebug()));
            return;
        }
        // If we reach here, no preprocessing is needed for this object.
    }

    #[inline]
    pub unsafe fn EncodeExternalPointerSlot(this: *mut Self, mut slot: ExternalPointerSlot) {
        let value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_));
        Self::EncodeExternalPointerSlot_usize(this, slot, value);
    }

    #[inline]
    pub unsafe fn EncodeExternalPointerSlot_usize(this: *mut Self, mut slot: ExternalPointerSlot, value: usize) {
        // Note it's possible that `value != slot.load(...)`, e.g. after
        // AccessorInfo::RemoveCallbackRedirectionForSerialization() and other
        // similar functions.
        let encoder_value = ExternalReferenceEncoder::Encode(&raw const (*this).extref_encoder_, value);
        let encoded =
            EncodedExternalReference::new(slot.exact_tag(), encoder_value.is_from_api(), encoder_value.index());
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        ExternalPointerSlot::ReplaceContentWithIndexForSerialization(
            &raw mut slot,
            no_gc,
            EncodedExternalReference::ToUint32(&raw const encoded),
        );
    }

    #[inline]
    pub unsafe fn EncodeExternalPointerSlotWithTagRange(this: *mut Self, mut slot: ExternalPointerSlot) {
        let value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_));
        let tag = ExternalPointerSlot::load_tag(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_));
        let encoder_value = ExternalReferenceEncoder::Encode(&raw const (*this).extref_encoder_, value);
        let encoded = EncodedExternalReference::new(tag, encoder_value.is_from_api(), encoder_value.index());
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        ExternalPointerSlot::ReplaceContentWithIndexForSerialization(
            &raw mut slot,
            no_gc,
            EncodedExternalReference::ToUint32(&raw const encoded),
        );
    }

    #[inline]
    pub unsafe fn PreProcessAccessorInfo(this: *mut Self, o: internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject>) {
        Self::EncodeExternalPointerSlot_usize(
            this,
            HeapObject::RawExternalPointerField(
                o.op_arrow() as *const HeapObject,
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
            AccessorInfo::getter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
        ); // Pass the non-redirected value.
        Self::EncodeExternalPointerSlot(
            this,
            HeapObject::RawExternalPointerField(
                o.op_arrow() as *const HeapObject,
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn PreProcessInterceptorInfo(
        this: *mut Self,
        o: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
    ) {
        let is_named = InterceptorInfo::is_named(o.op_arrow());
        if is_named {
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
                InterceptorInfo::named_getter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
                InterceptorInfo::named_setter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
                InterceptorInfo::named_query(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
                InterceptorInfo::named_descriptor(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
                InterceptorInfo::named_deleter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
                InterceptorInfo::named_enumerator(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
                InterceptorInfo::named_definer(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
        } else {
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
                InterceptorInfo::indexed_getter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
                InterceptorInfo::indexed_setter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
                InterceptorInfo::indexed_query(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
                InterceptorInfo::indexed_descriptor(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
                InterceptorInfo::indexed_deleter(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
                InterceptorInfo::indexed_enumerator(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
                InterceptorInfo::indexed_definer(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
                InterceptorInfo::indexed_index_of(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
            );
            Self::EncodeExternalPointerSlot_usize(
                this,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
                InterceptorInfo::indexed_iterable_to_list(
                    o.op_arrow(),
                    IsolateForSandbox::new_Isolate((*this).isolate_),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn PreProcessJSExternalObject(
        this: *mut Self,
        o: internal_Tagged_c3d49<JSExternalObject, Tagged_HeapObject>,
    ) {
        let value_slot = ExternalPointerSlot::new_T(&raw mut (*o.op_arrow()).value_, kExternalObjectValueTagRange);
        Self::EncodeExternalPointerSlotWithTagRange(this, value_slot);
    }

    #[inline]
    pub unsafe fn PreProcessFunctionTemplateInfo(
        this: *mut Self,
        o: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    ) {
        Self::EncodeExternalPointerSlot_usize(
            this,
            ExternalPointerSlot::new_58_58(&raw mut (*o.op_arrow()).callback_),
            FunctionTemplateInfo::callback(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_)),
        ); // Pass the non-redirected value.
    }

    #[inline]
    pub unsafe fn PreProcessCode(this: *mut Self, o: internal_Tagged_c3d49<Code, Tagged_HeapObject>) {
        // Clear disabled builtin flag to make snapshot state predictable.
        if Code::is_builtin(o.op_arrow()) {
            Code::set_is_disabled_builtin(o.op_arrow(), false);
            // Builtins might have source position tables generated during compilation
            // (e.g. RecordWriteSaveFP). Clear them for the snapshot as they are not
            // needed and read-only space expects no source positions.
            Code::clear_source_position_table_and_bytecode_offset_table(o.op_arrow());
        }
        Code::ClearInstructionStartForSerialization(o.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_));
        rt::check!(
            !Code::has_source_position_table_or_bytecode_offset_table(o.op_arrow()),
            V8_Fatal,
            c"!o->has_source_position_table_or_bytecode_offset_table()"
        );
        rt::check!(
            !Code::has_deoptimization_data_or_interpreter_data(o.op_arrow()),
            V8_Fatal,
            c"!o->has_deoptimization_data_or_interpreter_data()"
        );
        let _cmp = CmpEQImpl_1908(Code::js_dispatch_handle(o.op_arrow()), kNullJSDispatchHandle);
        rt::check!(_cmp, V8_Fatal, c"o->js_dispatch_handle() == kNullJSDispatchHandle");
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
    pub contents: unique_ptr_u8_array,
    /// The relocation table.
    pub tagged_slots: BitSet,
}

impl rt::Destroy for ReadOnlySegmentForSerialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySegmentForSerialization) { ReadOnlySegmentForSerialization::dtor(this) }
}

impl ReadOnlySegmentForSerialization {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BitSet::dtor(&raw mut (*this).tagged_slots);
        unique_ptr_u8_array::__Cr_dtor_1d923(&raw mut (*this).contents);
    }

    #[inline]
    pub unsafe fn ctor(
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
        (*this).contents =
            unique_ptr_u8_array::new_445(rt::operator_new(rt::array_size::<u8>(segment_size, 0)) as *mut u8);
        (*this).tagged_slots = BitSet::new(segment_size / kTaggedSize as usize);
        // .. because tagged_slots records a bit for each slot:
        // Ensure incoming pointers to this page are representable.
        let _cmp = CmpLTImpl_usize_usize(
            ReadOnlySpace::IndexOf(
                ReadOnlyHeap::read_only_space(Isolate::read_only_heap(isolate)),
                page as *const BasePage,
            ),
            1 << EncodedTagged::kPageIndexBits,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"isolate->read_only_heap()->read_only_space()->IndexOf(page) < 1UL << ro::EncodedTagged::kPageIndexBits"
        );
        MemCopy((*this).contents.get() as *mut rt::c_void, segment_start as *mut rt::c_void, segment_size);
        Self::PreProcessSegment(this, pre_processor);
    }

    #[inline]
    pub unsafe fn PreProcessSegment(this: *mut Self, pre_processor: *mut ObjectPreProcessor) {
        // Iterate the RO page and the contents copy in lockstep, preprocessing
        // objects as we go along.
        //
        // See also ObjectSerializer::OutputRawData.
        let segment_end = (*this).segment_start.wrapping_add((*this).segment_size);
        rt::local!(it, ReadOnlyPageObjectIterator);
        ReadOnlyPageObjectIterator::ctor_usize(
            it,
            (*this).page,
            (*this).segment_start,
            skip_free_space_or_filler::kYes,
        );
        let mut o = ReadOnlyPageObjectIterator::Next(it);
        while !o.is_null() {
            if o.address() >= segment_end {
                break;
            }
            let o_offset = o.base.ptr().wrapping_sub((*this).segment_start);
            let o_dst = ((*this).contents.get() as usize).wrapping_add(o_offset);
            ObjectPreProcessor::PreProcessIfNeeded(
                pre_processor,
                Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(o_dst), SourceLocation::CurrentIfDebug()),
            );
            o = ReadOnlyPageObjectIterator::Next(it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageSerializer {
    pub isolate_: *mut Isolate,
    pub sink_: *mut SnapshotByteSink,
    pub pre_processor_: ObjectPreProcessor,
}

impl ReadOnlyHeapImageSerializer {
    #[inline]
    pub unsafe fn Serialize(isolate: *mut Isolate, sink: *mut SnapshotByteSink) {
        {
            rt::local!(t_1, Self);
            Self::ctor(t_1, isolate, sink);
            Self::SerializeImpl(t_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, sink: *mut SnapshotByteSink) {
        (*this).isolate_ = isolate;
        (*this).sink_ = sink;
        ObjectPreProcessor::ctor(&raw mut (*this).pre_processor_, isolate);
    }

    #[inline]
    pub unsafe fn SerializeImpl(this: *mut Self) {
        let ro_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap((*this).isolate_));
        // Allocate all pages first s.t. the deserializer can easily handle forward
        // references (e.g.: an object on page i points at an object on page i+1).
        let range_1 = ReadOnlySpace::pages(ro_space);
        let mut begin_1 = vector_ReadOnlyPage_ptr::begin_const(range_1);
        let end_1 = vector_ReadOnlyPage_ptr::end_const(range_1);
        while !__Cr_op_eq_T_T_1f82b::<*mut ReadOnlyPage>(begin_1, end_1) {
            let page = *begin_1.op_deref() as *const ReadOnlyPage;
            Self::EmitAllocatePage(this, page);
            __wrap_iter::<*const *mut ReadOnlyPage>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        // Now write the page contents.
        let range_2 = ReadOnlySpace::pages(ro_space);
        let mut begin_2 = vector_ReadOnlyPage_ptr::begin_const(range_2);
        let end_2 = vector_ReadOnlyPage_ptr::end_const(range_2);
        while !__Cr_op_eq_T_T_1f82b::<*mut ReadOnlyPage>(begin_2, end_2) {
            let page = *begin_2.op_deref() as *const ReadOnlyPage;
            Self::SerializePage(this, page);
            __wrap_iter::<*const *mut ReadOnlyPage>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        Self::EmitReadOnlyRootsTable(this);
        SnapshotByteSink::Put((*this).sink_, kFinalizeReadOnlySpace as u8, c"space end".as_ptr());
        SnapshotByteSink::PutUint30(
            (*this).sink_,
            Isolate::next_unique_sfi_id((*this).isolate_),
            c"shared function info ID".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn IndexOf(this: *mut Self, page: *const ReadOnlyPage) -> u32 {
        let ro_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap((*this).isolate_));
        ReadOnlySpace::IndexOf(ro_space, page as *const BasePage) as u32
    }

    #[inline]
    pub unsafe fn EmitAllocatePage(this: *mut Self, page: *const ReadOnlyPage) {
        SnapshotByteSink::Put((*this).sink_, kAllocatePageAt as u8, c"fixed page begin".as_ptr());
        SnapshotByteSink::PutUint30((*this).sink_, Self::IndexOf(this, page), c"page index".as_ptr());
        SnapshotByteSink::PutUint30(
            (*this).sink_,
            BasePage::HighWaterMark(page as *const BasePage).wrapping_sub(BasePage::area_start(page as *const BasePage))
                as u32,
            c"area size in bytes".as_ptr(),
        );
        let page_addr = BasePage::ChunkAddress(page as *const BasePage);
        SnapshotByteSink::PutUint32(
            (*this).sink_,
            V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(page_addr),
            c"page start offset".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageSerializer_UnmappedBody {
    pub start: usize,
    pub size: i32,
}

impl ReadOnlyHeapImageSerializer {
    #[inline]
    pub unsafe fn GetUnmappedBody(
        obj: Tagged_HeapObject,
    ) -> __Cr_optional_15d95<ReadOnlyHeapImageSerializer_UnmappedBody> {
        // We must check for WasmNull before any of the other TryCast<...> below
        // attempt to load obj's instance type.
        let mut wasm_null = internal_Tagged_c3d49::<WasmNull, Tagged_HeapObject>::new();
        if TryCast_WasmNull_HeapObject_Tagged(obj, &raw mut wasm_null) {
            return __Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_new_T_389_124fd(
                ReadOnlyHeapImageSerializer_UnmappedBody { start: wasm_null.base.address(), size: WasmNull::kSize },
            );
        }
        let mut free_space = internal_Tagged_c3d49::<FreeSpace, Tagged_HeapObject>::new();
        if TryCast_FreeSpace_HeapObject_Tagged(obj, &raw mut free_space) {
            return __Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_new_T_389_124fd(
                ReadOnlyHeapImageSerializer_UnmappedBody {
                    start: free_space.base.address().wrapping_add(size_of::<FreeSpace>()),
                    size: FreeSpace::Size(free_space.op_arrow()).wrapping_sub(size_of::<FreeSpace>() as i32),
                },
            );
        }
        let mut hole = internal_Tagged_c3d49::<Hole, Tagged_HeapObject>::new();
        if TryCast_Hole_HeapObject_Tagged(obj, &raw mut hole) {
            return __Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_new_T_389_124fd(
                ReadOnlyHeapImageSerializer_UnmappedBody {
                    start: hole.base.address().wrapping_add(size_of::<HeapObject>()),
                    size: (size_of::<Hole>() - size_of::<HeapObject>()) as i32,
                },
            );
        }
        __Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn SerializePage(this: *mut Self, page: *const ReadOnlyPage) {
        let mut pos = BasePage::area_start(page as *const BasePage);
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(
                c"[ro serializer] Serializing page %p -> %p\n".as_ptr(),
                rt::va!(
                    BasePage::area_start(page as *const BasePage) as *mut i8,
                    BasePage::HighWaterMark(page as *const BasePage) as *mut i8
                ),
            );
        }
        rt::local!(it, ReadOnlyPageObjectIterator);
        ReadOnlyPageObjectIterator::ctor(it, page, skip_free_space_or_filler::kNo);
        loop {
            let obj = ReadOnlyPageObjectIterator::Next(it);
            if obj.is_null() || HeapObject::address(obj.op_arrow()) == BasePage::HighWaterMark(page as *const BasePage)
            {
                // We have either reached the end of the allocated part of the page,
                // either by exhausting the iterator, or by hitting the high water mark
                // filler.

                if obj.is_null() {
                    // If we reached the end of the page by exhausting the iterator, we
                    // didn't see a page-ending filler, so our last object must have
                    // exactly fit the end of the page.
                    let _cmp = CmpEQImpl_usize_usize(
                        BasePage::HighWaterMark(page as *const BasePage),
                        BasePage::area_end(page as *const BasePage),
                    );
                    rt::check!(_cmp, V8_Fatal, c"page->HighWaterMark() == page->area_end()");
                } else {
                    // Otherwise, this must be a filler which reaches the end of the page.
                    rt::check!(IsFreeSpaceOrFiller(obj), V8_Fatal, c"IsFreeSpaceOrFiller(obj)");
                    let _cmp = CmpEQImpl_usize_usize(
                        HeapObject::address(obj.op_arrow()).wrapping_add(HeapObject::Size(obj.op_arrow()) as usize),
                        BasePage::area_end(page as *const BasePage),
                    );
                    rt::check!(_cmp, V8_Fatal, c"obj->address() + obj->Size() == page->area_end()");
                }
                // Either way, do the remaining serialization up to the water mark.
                let segment_size = BasePage::HighWaterMark(page as *const BasePage).wrapping_sub(pos) as isize;
                if segment_size > 0 {
                    rt::local!(segment, ReadOnlySegmentForSerialization);
                    ReadOnlySegmentForSerialization::ctor(
                        segment,
                        (*this).isolate_,
                        page,
                        pos,
                        segment_size as usize,
                        &raw mut (*this).pre_processor_,
                    );
                    let _segment = rt::guard(segment);
                    Self::EmitSegment(this, segment);
                }
                return;
            }
            // Otherwise, continue iterating until we see a section we want to skip.
            // Some objects (e.g. FreeSpace) won't care about their body contents, so
            // we don't want to serialize them.
            let mut unmapped_body = Self::GetUnmappedBody(obj);
            if !__Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_to_bool_const_7821f(
                &raw const unmapped_body,
            ) {
                continue;
            }
            if (*__Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_op_arrow_35013(
                &raw mut unmapped_body,
            ))
            .size
                == 0
            {
                continue;
            }
            // Serialize a segment from the current pos, up to the start of the
            // unmapped body.
            let segment_size = (*__Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_op_arrow_35013(
                &raw mut unmapped_body,
            ))
            .start
            .wrapping_sub(pos) as isize;
            if segment_size > 0 {
                rt::local!(segment, ReadOnlySegmentForSerialization);
                ReadOnlySegmentForSerialization::ctor(
                    segment,
                    (*this).isolate_,
                    page,
                    pos,
                    segment_size as usize,
                    &raw mut (*this).pre_processor_,
                );
                let _segment_2 = rt::guard(segment);
                Self::EmitSegment(this, segment);
            }
            if (*v8_flags.p()).trace_serializer.to_bool() {
                PrintF(
                    c"[ro serializer] * Skipping %p -> %p because of ".as_ptr(),
                    rt::va!(
                        (pos as *mut i8).offset(segment_size),
                        (pos as *mut i8).offset(segment_size).offset(
                            (*__Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_op_arrow_35013(
                                &raw mut unmapped_body
                            ))
                            .size as isize
                        )
                    ),
                );
                ShortPrint__IO_FILE_ptr::<1>(obj.base, *stdout.p());
                PrintF(c"\n".as_ptr(), rt::va!());
            }
            pos = pos.wrapping_add(
                segment_size.wrapping_add(
                    (*__Cr_optional_15d95::<ReadOnlyHeapImageSerializer_UnmappedBody>::__Cr_op_arrow_35013(
                        &raw mut unmapped_body,
                    ))
                    .size as isize,
                ) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn EmitSegment(this: *mut Self, segment: *const ReadOnlySegmentForSerialization) {
        if (*segment).segment_size == 0 {
            return;
        }
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(
                c"[ro serializer] * Serializing segment %p -> %p\n".as_ptr(),
                rt::va!(
                    (*segment).segment_start as *mut i8,
                    ((*segment).segment_start as *mut i8).add((*segment).segment_size)
                ),
            );
        }
        SnapshotByteSink::Put((*this).sink_, kSegment as u8, c"segment begin".as_ptr());
        SnapshotByteSink::PutUint30((*this).sink_, Self::IndexOf(this, (*segment).page), c"page index".as_ptr());
        SnapshotByteSink::PutUint30((*this).sink_, (*segment).segment_offset as u32, c"segment start offset".as_ptr());
        SnapshotByteSink::PutUint30((*this).sink_, (*segment).segment_size as u32, c"segment byte size".as_ptr());
        SnapshotByteSink::PutRaw(
            (*this).sink_,
            (*segment).contents.get(),
            (*segment).segment_size as i32 as usize,
            c"page".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitReadOnlyRootsTable(this: *mut Self) {
        SnapshotByteSink::Put((*this).sink_, kReadOnlyRootsTable as u8, c"read only roots table".as_ptr());
    }
}

impl ReadOnlySerializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, flags: Flags<u32, u32>) {
        RootsSerializer::ctor(this as *mut RootsSerializer, isolate, flags, root_index::kFirstReadOnlyRoot);
        *(this as *mut *const rt::Table) = &raw const ReadOnlySerializer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ReadOnlySerializer_VTABLE.0.0.slots as *const rt::Table;
        Serializer::OutputStatistics(this as *mut Serializer, c"ReadOnlySerializer".as_ptr());
        RootsSerializer::dtor(this as *mut RootsSerializer);
    }

    /// Serializes the entire ReadOnlySpace as well as the ReadOnlyRoots table.
    pub unsafe fn Serialize(this: *mut Self) {
        ReadOnlyHeapImageSerializer::Serialize(
            Serializer::isolate(this as *const Serializer),
            &raw mut (*this).base.base.sink_,
        );
        rt::local!(it, ReadOnlyHeapObjectIterator);
        ReadOnlyHeapObjectIterator::ctor(it, Isolate::read_only_heap(Serializer::isolate(this as *const Serializer)));
        let mut o = ReadOnlyHeapObjectIterator::Next(it);
        while !o.is_null() {
            'next: {
                if IsInaccessible(o) {
                    break 'next;
                }
                RootsSerializer::CheckRehashability(this as *mut RootsSerializer, o);
                if (*v8_flags.p()).serialization_statistics.to_bool() {
                    Serializer::CountAllocation(
                        this as *mut Serializer,
                        HeapObject::map(o.op_arrow()),
                        HeapObject::Size(o.op_arrow()),
                        snapshot_space::kReadOnlyHeap,
                    );
                }
            }
            o = ReadOnlyHeapObjectIterator::Next(it);
        }
        Serializer::Pad(this as *mut Serializer, 0);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySerializer_vtable {
    pub destroy: unsafe fn(*mut ReadOnlySerializer),
    pub delete: unsafe fn(*mut ReadOnlySerializer),
    pub VisitRootPointers: unsafe fn(*mut ReadOnlySerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ReadOnlySerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ReadOnlySerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ReadOnlySerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut ReadOnlySerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ReadOnlySerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut ReadOnlySerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut ReadOnlySerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut ReadOnlySerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const ReadOnlySerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut ReadOnlySerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut ReadOnlySerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for ReadOnlySerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySerializer) { ReadOnlySerializer::dtor(this) }
}

pub static ReadOnlySerializer_VTABLE: rt::Const<(rt::VTable<ReadOnlySerializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReadOnlySerializer_vtable {
            destroy: ReadOnlySerializer::dtor,
            delete: |p0| unsafe {
                ReadOnlySerializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootsSerializer::VisitRootPointers(
                    p0 as *mut RootsSerializer,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootsSerializer::Synchronize(p0 as *mut RootsSerializer, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
            SerializeDeferredObject: |p0, p1| unsafe {
                Serializer::SerializeDeferredObject(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            SerializeObjectImpl: |p0, p1, p2| unsafe {
                ReadOnlySerializer::SerializeObjectImpl(p0, rt::same_bytes(p1), p2)
            },
            MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
            SerializeSlicedStringsAsSequentialStrings: |p0| unsafe {
                Serializer::SerializeSlicedStringsAsSequentialStrings(p0 as *const Serializer)
            },
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer(p0 as *mut Serializer) },
            SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
                Serializer::SerializeTrustedExternalReference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

impl ReadOnlySerializer {
    #[inline]
    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        o: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}
