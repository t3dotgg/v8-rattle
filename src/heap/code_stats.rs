// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/code-stats.cc, src/heap/code-stats.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::large_spaces::{LargeObjectSpace, LargeObjectSpaceObjectIterator, OldLargeObjectSpace};
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase, PagedSpaceObjectIterator};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{
    IsAbstractCode, IsCode_Tagged_HeapObject, IsExternalString, IsScript_Tagged_HeapObject,
};
use crate::src::objects::script::Script;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};

impl CodeStatistics {
    /// Record code statistics.
    pub unsafe fn RecordCodeAndMetadataStatistics(object: Tagged_HeapObject, isolate: *mut Isolate) {
        if IsScript_Tagged_HeapObject(object) {
            let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            // Log the size of external source code.
            let source = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script.op_arrow()).base.base);
            if IsExternalString(source) {
                let external_source_string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalString>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut size = Isolate::external_script_source_size(isolate);
                size = size.wrapping_add(ExternalString::ExternalPayloadSize(external_source_string.op_arrow()));
                Isolate::set_external_script_source_size(isolate, size);
            }
        } else if IsAbstractCode(object) {
            // Record code+metadata statistics.
            let abstract_code = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AbstractCode>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let mut size = AbstractCode::SizeIncludingMetadata(abstract_code.op_arrow());
            if IsCode_Tagged_HeapObject(abstract_code.base) {
                size = size.wrapping_add(Isolate::code_and_metadata_size(isolate));
                Isolate::set_code_and_metadata_size(isolate, size);
            } else {
                size = size.wrapping_add(Isolate::bytecode_and_metadata_size(isolate));
                Isolate::set_bytecode_and_metadata_size(isolate, size);
            }
        }
    }

    /// Reset code size related statistics
    pub unsafe fn ResetCodeAndMetadataStatistics(isolate: *mut Isolate) {
        Isolate::set_code_and_metadata_size(isolate, 0);
        Isolate::set_bytecode_and_metadata_size(isolate, 0);
        Isolate::set_external_script_source_size(isolate, 0);
    }

    /// Collect statistics related to code size.
    /// Collects code size statistics:
    /// - code and metadata size
    /// - by code kind (only in debug mode)
    pub unsafe fn CollectCodeStatistics(space: *mut PagedSpace, isolate: *mut Isolate) {
        rt::local!(obj_it, PagedSpaceObjectIterator);
        PagedSpaceObjectIterator::ctor(obj_it, Isolate::heap(isolate), space as *const PagedSpaceBase);
        let _obj_it = rt::guard(obj_it);
        let mut obj = PagedSpaceObjectIterator::Next(obj_it);
        while !obj.is_null() {
            Self::RecordCodeAndMetadataStatistics(obj, isolate);
            obj = PagedSpaceObjectIterator::Next(obj_it);
        }
    }

    /// Collect statistics related to code size from large object space.
    /// Collects code size statistics in OldLargeObjectSpace:
    /// - code and metadata size
    /// - by code kind (only in debug mode)
    pub unsafe fn CollectCodeStatistics_OldLargeObjectSpace_ptr(
        space: *mut OldLargeObjectSpace,
        isolate: *mut Isolate,
    ) {
        rt::local!(obj_it, LargeObjectSpaceObjectIterator);
        LargeObjectSpaceObjectIterator::ctor(obj_it, space as *mut LargeObjectSpace);
        let _obj_it = rt::guard(obj_it);
        let mut obj = LargeObjectSpaceObjectIterator::Next(obj_it);
        while !obj.is_null() {
            Self::RecordCodeAndMetadataStatistics(obj, isolate);
            obj = LargeObjectSpaceObjectIterator::Next(obj_it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStatistics {
    pub _empty: u8,
}
