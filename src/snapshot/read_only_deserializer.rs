// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-deserializer.cc, src/snapshot/read-only-deserializer.h

use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kAccessorInfoGetterTag, kAccessorInfoSetterTag,
    kApiIndexedPropertyDefinerCallbackTag, kApiIndexedPropertyDeleterCallbackTag,
    kApiIndexedPropertyDescriptorCallbackTag, kApiIndexedPropertyEnumeratorCallbackTag,
    kApiIndexedPropertyGetterCallbackTag, kApiIndexedPropertyIndexOfCallbackTag,
    kApiIndexedPropertyIterableToListCallbackTag, kApiIndexedPropertyQueryCallbackTag,
    kApiIndexedPropertySetterCallbackTag, kApiNamedPropertyDefinerCallbackTag, kApiNamedPropertyDeleterCallbackTag,
    kApiNamedPropertyDescriptorCallbackTag, kApiNamedPropertyEnumeratorCallbackTag, kApiNamedPropertyGetterCallbackTag,
    kApiNamedPropertyQueryCallbackTag, kApiNamedPropertySetterCallbackTag, kNullAddress,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::{
    vector_ExternalPointerRegistryEntry, vector_ExternalPointerSlot, vector_ReadOnlyPage_ptr,
    vector_TrustedPointerRegistryEntry,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{HandleScope, direct_handle_HeapObject};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, ReadOnlyPage, ReadOnlySpace};
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    TrustedCast_Tagged_HeapObject, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::heap_object::{HeapObject, IsExposedTrustedObject};
use crate::src::objects::instance_type::{
    InstanceType, IsAccessorInfo_InstanceType, IsCode_InstanceType, IsFunctionTemplateInfo_InstanceType,
    IsInterceptorInfo_InstanceType, IsJSExternalObject_InstanceType, IsString_InstanceType,
};
use crate::src::objects::js_objects::{JSExternalObject, kExternalObjectValueTagRange};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball_predicates::IsInaccessible;
use crate::src::objects::slots::ExternalPointerSlot;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::segmented_table::SegmentedTableBase_UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTagFromInstanceType;
use crate::src::snapshot::deserializer::{Deserializer, deserializer_snapshot_trust_level};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::read_only_serializer_deserializer::{
    Bytecode, EncodedExternalReference, kAllocatePage, kAllocatePageAt, kFinalizeReadOnlySpace, kReadOnlyRootsTable,
    kRelocateSegment, kSegment,
};
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::PrintF;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapImageDeserializer {
    pub source_: *mut SnapshotByteSource,
    pub isolate_: *mut Isolate,
}

impl ReadOnlyHeapImageDeserializer {
    #[inline]
    pub unsafe fn Deserialize(isolate: *mut Isolate, source: *mut SnapshotByteSource) {
        Self::DeserializeImpl(&mut Self::new(isolate, source));
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, source: *mut SnapshotByteSource) -> Self {
        Self { source_: source, isolate_: isolate }
    }

    #[inline]
    pub unsafe fn DeserializeImpl(this: *mut Self) {
        loop {
            let bytecode_as_int = SnapshotByteSource::Get((*this).source_) as i32;
            match bytecode_as_int as Bytecode {
                kAllocatePage => {
                    Self::AllocatePage(this, false);
                }
                kAllocatePageAt => {
                    Self::AllocatePage(this, true);
                }
                kSegment => {
                    Self::DeserializeSegment(this);
                }
                kRelocateSegment => {
                    // Handled together with kSegment.
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                kReadOnlyRootsTable => {
                    Self::DeserializeReadOnlyRootsTable(this);
                }
                kFinalizeReadOnlySpace => {
                    ReadOnlySpace::FinalizeSpaceForDeserialization(
                        (*this).ro_space(),
                        SnapshotByteSource::GetUint30((*this).source_) as i32,
                    );
                    return;
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub unsafe fn AllocatePage(this: *mut Self, fixed_offset: bool) {
        let _cmp = CmpEQImpl_bool_bool(true, fixed_offset);
        rt::check!(_cmp, V8_Fatal, c"true == fixed_offset");
        let expected_page_index = SnapshotByteSource::GetUint30((*this).source_) as usize;
        let area_size_in_bytes = SnapshotByteSource::GetUint30((*this).source_) as usize;
        let actual_page_index: usize = if fixed_offset {
            let compressed_page_addr = SnapshotByteSource::GetUint32((*this).source_);
            let pos = Isolate::cage_base((*this).isolate_).wrapping_add(compressed_page_addr as usize);
            ReadOnlySpace::AllocateNextPageAt((*this).ro_space(), pos)
        } else {
            ReadOnlySpace::AllocateNextPage((*this).ro_space())
        };
        let _cmp = CmpEQImpl_usize_usize(actual_page_index, expected_page_index);
        rt::check!(_cmp, V8_Fatal, c"actual_page_index == expected_page_index");
        ReadOnlySpace::InitializePageForDeserialization(
            (*this).ro_space(),
            (*this).PageAt(actual_page_index),
            area_size_in_bytes,
        );
    }

    #[inline]
    pub unsafe fn DeserializeSegment(this: *mut Self) {
        let page_index = SnapshotByteSource::GetUint30((*this).source_);
        let page = (*this).PageAt(page_index as usize);
        // Copy over raw contents.
        let start = BasePage::area_start(page as *const BasePage)
            .wrapping_add(SnapshotByteSource::GetUint30((*this).source_) as usize);
        let size_in_bytes = SnapshotByteSource::GetUint30((*this).source_) as i32;
        let _cmp = CmpLEImpl_usize_usize(
            start.wrapping_add(size_in_bytes as usize),
            BasePage::area_end(page as *const BasePage),
        );
        rt::check!(_cmp, V8_Fatal, c"start + size_in_bytes <= page->area_end()");
        SnapshotByteSource::CopyRaw((*this).source_, start as *mut rt::c_void, size_in_bytes as usize);
    }

    #[inline]
    pub unsafe fn PageAt(self, index: usize) -> *mut ReadOnlyPage {
        *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(self.ro_space()), index)
    }

    #[inline]
    pub unsafe fn DeserializeReadOnlyRootsTable(this: *mut Self) {
        let mut roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        ReadOnlyRoots::InitFromStaticRootsTable(&raw mut roots, Isolate::cage_base((*this).isolate_));
    }

    #[inline]
    pub unsafe fn ro_space(self) -> *mut ReadOnlySpace {
        ReadOnlyHeap::read_only_space(Isolate::read_only_heap(self.isolate_))
    }
}

impl ReadOnlyDeserializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: *const SnapshotData, can_rehash: bool) {
        Deserializer::<Isolate>::ctor(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::UntrustedPayload(data),
            SnapshotData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            deserializer_snapshot_trust_level::kTrusted,
        );
        *(this as *mut *const rt::Table) = &raw const ReadOnlyDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn DeserializeIntoIsolate(this: *mut Self) {
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        rt::local!(histogram_timer, NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            histogram_timer,
            Counters::snapshot_deserialize_rospace(Isolate::counters(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            ))),
            std::ptr::null_mut::<Isolate>(),
        );
        let _histogram_timer = rt::guard(histogram_timer);
        let _scope =
            rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)));
        ReadOnlyHeapImageDeserializer::Deserialize(
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
            Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>),
        );
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            HashSeed::InitializeRoots(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        }
        Self::PostProcessNewObjects(this);
        let roots =
            ReadOnlyRoots::new_Isolate_ptr(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        ReadOnlyRoots::VerifyNameForProtectorsPages(&raw const roots);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            Deserializer::<Isolate>::internal_Rehash_dc94b(this as *mut Deserializer<Isolate>);
        }
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotByteSource::length(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(c"[Deserializing read-only space (%zu bytes) took %0.3f ms]\n".as_ptr(), rt::va!(bytes, ms));
        }
    }
}

pub unsafe fn NoExternalReferencesCallback() {
    // The following check will trigger if a function or object template with
    // references to native functions have been deserialized from snapshot, but
    // no actual external references were provided when the isolate was created.
    rt::fatal!(V8_Fatal, c"No external references provided via API")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPostProcessor {
    pub isolate_: *mut Isolate,
    pub embedded_data_: EmbeddedData,
    pub external_pointer_slots_: vector_ExternalPointerSlot,
}

impl rt::Destroy for ObjectPostProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPostProcessor) { ObjectPostProcessor::dtor(this) }
}

impl ObjectPostProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ExternalPointerSlot::__Cr_dtor_6810b(&raw mut (*this).external_pointer_slots_);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            isolate_: isolate,
            embedded_data_: rt::room!(EmbeddedData),
            external_pointer_slots_: rt::room!(vector_ExternalPointerSlot),
        };
        this.embedded_data_ = EmbeddedData::FromBlob_Isolate_ptr(this.isolate_);
        this.external_pointer_slots_ = vector_ExternalPointerSlot::new();
        this
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) {
        if Builtins::kCodeObjectsAreInROSpace {
            Builtins::MarkInitialized(Isolate::builtins((*this).isolate_));
        }
        let mut registry = vector_ExternalPointerRegistryEntry::new();
        let _registry = rt::guard(&raw mut registry);
        vector_ExternalPointerRegistryEntry::__Cr_reserve_usize_4df19(
            &raw mut registry,
            vector_ExternalPointerSlot::size(&raw const (*this).external_pointer_slots_),
        );
        for slot in rt::each(
            vector_ExternalPointerSlot::begin(&raw mut (*this).external_pointer_slots_).__i_,
            vector_ExternalPointerSlot::end(&raw mut (*this).external_pointer_slots_).__i_,
        ) {
            vector_ExternalPointerRegistryEntry::emplace_back_u32_usize_ExternalPointerTag(
                &raw mut registry,
                (*slot).Relaxed_LoadHandle(),
                ExternalPointerSlot::load(slot, IsolateForSandbox::new_Isolate((*this).isolate_)),
                (*slot).exact_tag(),
            );
        }
        ReadOnlyArtifacts::set_external_pointer_registry(
            Isolate::read_only_artifacts((*this).isolate_),
            &raw mut registry,
        );
    }

    #[inline(always)]
    pub unsafe fn PostProcessIfNeeded(this: *mut Self, o: Tagged_HeapObject, instance_type: InstanceType) {
        if IsAccessorInfo_InstanceType(instance_type) {
            Self::PostProcessAccessorInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AccessorInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsInterceptorInfo_InstanceType(instance_type) {
            Self::PostProcessInterceptorInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsJSExternalObject_InstanceType(instance_type) {
            Self::PostProcessJSExternalObject(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSExternalObject>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsFunctionTemplateInfo_InstanceType(instance_type) {
            Self::PostProcessFunctionTemplateInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return;
        }
        if IsCode_InstanceType(instance_type) {
            Self::PostProcessCode(this, TrustedCast_Tagged_HeapObject::<Code>(o, SourceLocation::CurrentIfDebug()));
            return;
        }
        // If we reach here, no postprocessing is needed for this object.
    }

    #[inline]
    pub unsafe fn GetAnyExternalReferenceAt(this: *const Self, index: i32, is_api_reference: bool) -> usize {
        if is_api_reference {
            let refs = Isolate::api_external_references((*this).isolate_);
            let address: usize = if refs.is_null() {
                rt::fn_address(NoExternalReferencesCallback as unsafe fn())
            } else {
                *refs.offset(index as isize) as usize
            };
            return address;
        }
        // Note we allow `address` to be kNullAddress since some of our tests
        // rely on this (e.g. when testing an incompletely initialized ER table).
        ExternalReferenceTable::address(Isolate::external_reference_table_unsafe((*this).isolate_), index as u32)
    }

    #[inline]
    pub unsafe fn DecodeExternalPointerSlot(this: *mut Self, host: Tagged_HeapObject, mut slot: ExternalPointerSlot) {
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let encoded = EncodedExternalReference::FromUint32(ExternalPointerSlot::GetContentAsIndexAfterDeserialization(
            &raw mut slot,
            no_gc,
        ));
        let slot_value = Self::GetAnyExternalReferenceAt(this, encoded.index() as i32, encoded.is_api_reference() != 0);
        let tag = encoded.tag() as ExternalPointerTag;
        ExternalPointerSlot::init(
            &raw mut slot,
            IsolateForSandbox::new_Isolate((*this).isolate_),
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
        vector_ExternalPointerSlot::__Cr_emplace_back_T_1091_2584d(
            &raw mut (*this).external_pointer_slots_,
            ExternalPointerSlot::new(slot.base.address(), tag),
        );
    }

    #[inline]
    pub unsafe fn DecodeLazilyInitializedExternalPointerSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut slot: ExternalPointerSlot,
    ) {
        // Constructing no_gc here is not the intended use pattern (instead we
        // should pass it along the entire callchain); but there's little point of
        // doing that here - all of the code in this file relies on GC being
        // disabled, and that's guarded at entry points.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let encoded = EncodedExternalReference::FromUint32(ExternalPointerSlot::GetContentAsIndexAfterDeserialization(
            &raw mut slot,
            no_gc,
        ));
        let slot_value = Self::GetAnyExternalReferenceAt(this, encoded.index() as i32, encoded.is_api_reference() != 0);
        if slot_value == kNullAddress {
            ExternalPointerSlot::init_lazily_initialized(&raw mut slot);
        } else {
            let tag = encoded.tag() as ExternalPointerTag;
            ExternalPointerSlot::init(
                &raw mut slot,
                IsolateForSandbox::new_Isolate((*this).isolate_),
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
            vector_ExternalPointerSlot::__Cr_emplace_back_T_1091_2584d(
                &raw mut (*this).external_pointer_slots_,
                ExternalPointerSlot::new(slot.base.address(), tag),
            );
        }
    }

    #[inline]
    pub unsafe fn PostProcessAccessorInfo(this: *mut Self, o: internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject>) {
        Self::DecodeExternalPointerSlot(
            this,
            o.base,
            HeapObject::RawExternalPointerField(
                o.op_arrow() as *const HeapObject,
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
        Self::DecodeExternalPointerSlot(
            this,
            o.base,
            HeapObject::RawExternalPointerField(
                o.op_arrow() as *const HeapObject,
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        AccessorInfo::RestoreCallbackRedirectionAfterDeserialization(
            o.op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
    }

    #[inline]
    pub unsafe fn PostProcessInterceptorInfo(
        this: *mut Self,
        o: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
    ) {
        let is_named = InterceptorInfo::is_named(o.op_arrow());
        if is_named {
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            Self::DecodeLazilyInitializedExternalPointerSlot(
                this,
                o.base,
                HeapObject::RawExternalPointerField(
                    o.op_arrow() as *const HeapObject,
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
        InterceptorInfo::RestoreCallbackRedirectionAfterDeserialization(
            o.op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
    }

    #[inline]
    pub unsafe fn PostProcessJSExternalObject(
        this: *mut Self,
        o: internal_Tagged_c3d49<JSExternalObject, Tagged_HeapObject>,
    ) {
        Self::DecodeExternalPointerSlot(
            this,
            o.base,
            ExternalPointerSlot::new_T(&raw mut (*o.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn PostProcessFunctionTemplateInfo(
        this: *mut Self,
        o: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    ) {
        Self::DecodeExternalPointerSlot(
            this,
            o.base,
            ExternalPointerSlot::new_58_58(&raw mut (*o.op_arrow()).callback_),
        );
        FunctionTemplateInfo::RestoreCallbackRedirectionAfterDeserialization(
            o.op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
    }

    #[inline]
    pub unsafe fn PostProcessCode(this: *mut Self, o: internal_Tagged_c3d49<Code, Tagged_HeapObject>) {
        ExposedTrustedObject::InitAndPublish(o.op_arrow() as *mut ExposedTrustedObject, (*this).isolate_);
        CodeWrapper::set_code(Code::wrapper(o.op_arrow()).op_arrow(), o, UPDATE_WRITE_BARRIER);
        // RO space only contains builtin Code objects which don't have an
        // attached InstructionStream.
        let builtin = Code::builtin_id(o.op_arrow());
        Builtins::set_code(Isolate::builtins((*this).isolate_), builtin, o);
        // Mark disabled builtins as such (RO space serializer resets this flag).
        if Builtins::IsDisabled(builtin) {
            Code::set_is_disabled_builtin(o.op_arrow(), true);
        }
        Code::SetInstructionStartForOffHeapBuiltin(
            o.op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
            EmbeddedData::InstructionStartOf(&raw const (*this).embedded_data_, builtin),
        );
    }
}

impl ReadOnlyDeserializer {
    pub unsafe fn PostProcessNewObjects(this: *mut Self) {
        // Since we are not deserializing individual objects we need to scan the
        // heap and search for objects that need post-processing.
        //
        // See also Deserializer<IsolateT>::PostProcessNewObject.

        let _unseal_scope = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(
            &raw mut (*Isolate::external_pointer_table(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )))
            .base
            .base
            .base
            .base,
        ));
        let _trusted_unseal_scope = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(
            &raw mut (*Isolate::trusted_pointer_table(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )))
            .base
            .base
            .base,
        ));
        let mut post_processor =
            ObjectPostProcessor::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        let _post_processor = rt::guard(&raw mut post_processor);
        rt::local!(it, ReadOnlyHeapObjectIterator);
        ReadOnlyHeapObjectIterator::ctor(
            it,
            Isolate::read_only_heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
        );
        let mut trusted_pointer_entries = vector_TrustedPointerRegistryEntry::new();
        let _trusted_pointer_entries = rt::guard(&raw mut trusted_pointer_entries);
        vector_TrustedPointerRegistryEntry::__Cr_reserve_usize_4df19(
            &raw mut trusted_pointer_entries,
            crate::builtin_definitions::COUNT as usize,
        );
        let mut o = ReadOnlyHeapObjectIterator::Next(it);
        while !o.is_null() {
            'next: {
                if IsInaccessible(o) {
                    break 'next;
                }
                let instance_type = Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow());
                if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
                    if IsString_InstanceType(instance_type) {
                        let str_ = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                            o,
                            SourceLocation::CurrentIfDebug(),
                        );
                        Name::set_raw_hash_field(str_.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
                        Name::EnsureHash(str_.op_arrow() as *mut Name);
                    } else if HeapObject::NeedsRehashing_InstanceType(o.op_arrow(), instance_type) {
                        Deserializer::<Isolate>::PushObjectToRehash(
                            this as *mut Deserializer<Isolate>,
                            direct_handle_HeapObject(
                                o,
                                Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
                            ),
                        );
                    }
                }
                ObjectPostProcessor::PostProcessIfNeeded(&raw mut post_processor, o, instance_type);
                if IsExposedTrustedObject(o) {
                    let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(HeapLayout::InAnySharedSpace(o));
                    let tag = TrustedPointerTagFromInstanceType(instance_type, shared);
                    let exposed =
                        TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(o, SourceLocation::CurrentIfDebug());
                    let handle = ExposedTrustedObject::self_trusted_pointer_handle(exposed.op_arrow());
                    vector_TrustedPointerRegistryEntry::emplace_back_u32_ref_usize_a6fe(
                        &raw mut trusted_pointer_entries,
                        handle,
                        exposed.base.base.ptr(),
                        tag,
                    );
                }
            }
            o = ReadOnlyHeapObjectIterator::Next(it);
        }
        ObjectPostProcessor::Finalize(&raw mut post_processor);
        ReadOnlyArtifacts::set_trusted_pointer_registry(
            Isolate::read_only_artifacts(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            &raw mut trusted_pointer_entries,
        );
    }
}

/// Deserializes the read-only blob and creates the read-only roots table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyDeserializer {
    pub base: Deserializer<Isolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyDeserializer_vtable {
    pub destroy: unsafe fn(*mut ReadOnlyDeserializer),
    pub delete: unsafe fn(*mut ReadOnlyDeserializer),
    pub VisitRootPointers: unsafe fn(*mut ReadOnlyDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ReadOnlyDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ReadOnlyDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ReadOnlyDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut ReadOnlyDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ReadOnlyDeserializer) -> GarbageCollector,
}

impl rt::Destroy for ReadOnlyDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlyDeserializer) { ReadOnlyDeserializer::dtor(this) }
}

pub static ReadOnlyDeserializer_VTABLE: rt::Const<(rt::VTable<ReadOnlyDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReadOnlyDeserializer_vtable {
            destroy: ReadOnlyDeserializer::dtor,
            delete: |p0| unsafe {
                ReadOnlyDeserializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2479d(
                    p0 as *mut Deserializer<Isolate>,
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
            Synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::internal_Synchronize_SyncTag_70fcf(p0 as *mut Deserializer<Isolate>, p1)
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl ReadOnlyDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Deserializer::<Isolate>::internal_dtor_3c613(this as *mut Deserializer<Isolate>);
    }
}
