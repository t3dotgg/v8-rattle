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
    Cast_AbstractCode_HeapObject_Tagged, Cast_ExternalString_Object_Tagged, Cast_Script_HeapObject_Tagged,
};
use crate::src::objects::heap_object::{
    IsAbstractCode, IsCode_Tagged_HeapObject, IsExternalString, IsScript_Tagged_HeapObject,
};
use crate::src::objects::script::Script;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};

impl CodeStatistics {
    // Record code statistics.
    pub unsafe fn RecordCodeAndMetadataStatistics(object: Tagged_HeapObject, isolate: *mut Isolate) {
        if IsScript_Tagged_HeapObject(object) {
            let script = Cast_Script_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
            // Log the size of external source code.
            let source = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script.op_arrow()).base.base);
            if IsExternalString(source) {
                let external_source_string =
                    Cast_ExternalString_Object_Tagged(source, SourceLocation::CurrentIfDebug());
                let mut size = Isolate::external_script_source_size(isolate);
                size = size.wrapping_add(ExternalString::ExternalPayloadSize(external_source_string.op_arrow()));
                Isolate::set_external_script_source_size(isolate, size);
            }
        } else if IsAbstractCode(object) {
            // Record code+metadata statistics.
            let abstract_code = Cast_AbstractCode_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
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

    pub unsafe fn ResetCodeAndMetadataStatistics(isolate: *mut Isolate) {
        Isolate::set_code_and_metadata_size(isolate, 0);
        Isolate::set_bytecode_and_metadata_size(isolate, 0);
        Isolate::set_external_script_source_size(isolate, 0);
    }

    // Collects code size statistics:
    // - code and metadata size
    // - by code kind (only in debug mode)
    pub unsafe fn CollectCodeStatistics(space: *mut PagedSpace, isolate: *mut Isolate) {
        let mut obj_it = rt::room!(PagedSpaceObjectIterator);
        PagedSpaceObjectIterator::ctor(&raw mut obj_it, Isolate::heap(isolate), space as *const PagedSpaceBase);
        let _obj_it = rt::guard(&raw mut obj_it);
        let mut obj = PagedSpaceObjectIterator::Next(&raw mut obj_it);
        while !obj.is_null() {
            Self::RecordCodeAndMetadataStatistics(obj, isolate);
            obj = PagedSpaceObjectIterator::Next(&raw mut obj_it);
        }
    }

    // Collects code size statistics in OldLargeObjectSpace:
    // - code and metadata size
    // - by code kind (only in debug mode)
    pub unsafe fn CollectCodeStatistics_OldLargeObjectSpace_ptr(
        space: *mut OldLargeObjectSpace,
        isolate: *mut Isolate,
    ) {
        let mut obj_it = rt::room!(LargeObjectSpaceObjectIterator);
        LargeObjectSpaceObjectIterator::ctor(&raw mut obj_it, space as *mut LargeObjectSpace);
        let _obj_it = rt::guard(&raw mut obj_it);
        let mut obj = LargeObjectSpaceObjectIterator::Next(&raw mut obj_it);
        while !obj.is_null() {
            Self::RecordCodeAndMetadataStatistics(obj, isolate);
            obj = LargeObjectSpaceObjectIterator::Next(&raw mut obj_it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStatistics {
    pub _empty: u8,
}
