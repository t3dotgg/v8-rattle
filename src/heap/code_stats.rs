// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/code-stats.cc, src/heap/code-stats.h

use crate::src::execution::isolate::Isolate;
use crate::src::heap::large_spaces::{LargeObjectSpaceObjectIterator, OldLargeObjectSpace};
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceObjectIterator};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_abstract_code, is_code_heap_object, is_external_string, is_script_heap_object,
};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStatistics {
    pub _empty: u8,
}

impl CodeStatistics {
    /// Record code statistics.
    pub unsafe fn record_code_and_metadata_statistics(object: TaggedHeapObject, isolate: Ptr<Isolate>) {
        if is_script_heap_object(object) {
            let script = cast::<Script, HeapObject, _, Tagged<Script>>(object);
            // Log the size of external source code.
            let source = TaggedObject::from_tagged_impl(script.source().base.base);
            if is_external_string(source) {
                let external_source_string = cast::<ExternalString, Object, _, Tagged<ExternalString>>(source);
                let mut size = isolate.external_script_source_size();
                size = size.wrapping_add(external_source_string.external_payload_size());
                isolate.set_external_script_source_size(size);
            }
        } else if is_abstract_code(object) {
            // Record code+metadata statistics.
            let abstract_code = cast::<AbstractCode, HeapObject, _, Tagged<AbstractCode>>(object);
            let mut size = abstract_code.size_including_metadata();
            if is_code_heap_object(abstract_code.base) {
                size = size.wrapping_add(isolate.code_and_metadata_size());
                isolate.set_code_and_metadata_size(size);
            } else {
                size = size.wrapping_add(isolate.bytecode_and_metadata_size());
                isolate.set_bytecode_and_metadata_size(size);
            }
        }
    }

    /// Reset code size related statistics
    pub unsafe fn reset_code_and_metadata_statistics(isolate: Ptr<Isolate>) {
        isolate.set_code_and_metadata_size(0);
        isolate.set_bytecode_and_metadata_size(0);
        isolate.set_external_script_source_size(0);
    }

    /// Collect statistics related to code size.
    /// Collects code size statistics:
    /// - code and metadata size
    /// - by code kind (only in debug mode)
    pub unsafe fn collect_code_statistics(space: Ptr<PagedSpace>, isolate: Ptr<Isolate>) {
        rt::object!(obj_it = PagedSpaceObjectIterator::construct(isolate.heap_mut(), space.cast()));
        let mut obj = obj_it.next();
        while !obj.is_null() {
            Self::record_code_and_metadata_statistics(obj, isolate);
            obj = obj_it.next();
        }
    }

    /// Collect statistics related to code size from large object space.
    /// Collects code size statistics in OldLargeObjectSpace:
    /// - code and metadata size
    /// - by code kind (only in debug mode)
    pub unsafe fn collect_code_statistics_old_large_object_space(
        space: Ptr<OldLargeObjectSpace>,
        isolate: Ptr<Isolate>,
    ) {
        rt::object!(obj_it = LargeObjectSpaceObjectIterator::construct(space.cast()));
        let mut obj = obj_it.next();
        while !obj.is_null() {
            Self::record_code_and_metadata_statistics(obj, isolate);
            obj = obj_it.next();
        }
    }
}
