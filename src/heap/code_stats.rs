// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/code-stats.cc, src/heap/code-stats.h

use crate::src::execution::isolate::Isolate;
use crate::src::heap::large_spaces::{LargeObjectSpace, LargeObjectSpaceObjectIterator, OldLargeObjectSpace};
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase, PagedSpaceObjectIterator};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_abstract_code, is_code_heap_object, is_external_string, is_script_heap_object,
};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::string::ExternalString;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStatistics {
    pub _empty: u8,
}

impl CodeStatistics {
    /// Record code statistics.
    pub unsafe fn record_code_and_metadata_statistics(object: TaggedHeapObject, isolate: *mut Isolate) {
        if is_script_heap_object(object) {
            let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(object);
            // Log the size of external source code.
            let source = TaggedObject::from_tagged_impl(Script::source(script.arrow()).base.base);
            if is_external_string(source) {
                let external_source_string =
                    cast::<TaggedObject, Tagged<ExternalString>, ExternalString, Object>(source);
                let mut size = Isolate::external_script_source_size(isolate);
                size = size.wrapping_add(ExternalString::external_payload_size(external_source_string.arrow()));
                Isolate::set_external_script_source_size(isolate, size);
            }
        } else if is_abstract_code(object) {
            // Record code+metadata statistics.
            let abstract_code = cast::<TaggedHeapObject, Tagged<AbstractCode>, AbstractCode, HeapObject>(object);
            let mut size = AbstractCode::size_including_metadata(abstract_code.arrow());
            if is_code_heap_object(abstract_code.base) {
                size = size.wrapping_add(Isolate::code_and_metadata_size(isolate));
                Isolate::set_code_and_metadata_size(isolate, size);
            } else {
                size = size.wrapping_add(Isolate::bytecode_and_metadata_size(isolate));
                Isolate::set_bytecode_and_metadata_size(isolate, size);
            }
        }
    }

    /// Reset code size related statistics
    pub unsafe fn reset_code_and_metadata_statistics(isolate: *mut Isolate) {
        Isolate::set_code_and_metadata_size(isolate, 0);
        Isolate::set_bytecode_and_metadata_size(isolate, 0);
        Isolate::set_external_script_source_size(isolate, 0);
    }

    /// Collect statistics related to code size.
    /// Collects code size statistics:
    /// - code and metadata size
    /// - by code kind (only in debug mode)
    pub unsafe fn collect_code_statistics(space: *mut PagedSpace, isolate: *mut Isolate) {
        rt::object!(
            obj_it = PagedSpaceObjectIterator::construct(Isolate::heap_mut(isolate), space as *const PagedSpaceBase)
        );
        let mut obj = PagedSpaceObjectIterator::next(obj_it);
        while !obj.is_null() {
            Self::record_code_and_metadata_statistics(obj, isolate);
            obj = PagedSpaceObjectIterator::next(obj_it);
        }
    }

    /// Collect statistics related to code size from large object space.
    /// Collects code size statistics in OldLargeObjectSpace:
    /// - code and metadata size
    /// - by code kind (only in debug mode)
    pub unsafe fn collect_code_statistics_old_large_object_space(
        space: *mut OldLargeObjectSpace,
        isolate: *mut Isolate,
    ) {
        rt::object!(obj_it = LargeObjectSpaceObjectIterator::construct(space as *mut LargeObjectSpace));
        let mut obj = LargeObjectSpaceObjectIterator::next(obj_it);
        while !obj.is_null() {
            Self::record_code_and_metadata_statistics(obj, isolate);
            obj = LargeObjectSpaceObjectIterator::next(obj_it);
        }
    }
}
