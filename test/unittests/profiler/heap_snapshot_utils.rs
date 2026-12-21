// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-utils.cc, test/unittests/profiler/heap-snapshot-utils.h

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_profiler::HeapProfiler;
use crate::lib::deque::eq;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::string::string;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType, HeapSnapshot,
};
use crate::third_party::libc__::src::src::string::stoi;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn get_entry_for<T: Copy>(
    isolate: Ptr<Isolate>,
    snapshot: Ptr<HeapSnapshot>,
    object: Ptr<T>,
) -> Ptr<HeapEntry> {
    get_entry_for_heap_object_header(isolate, snapshot, HeapObjectHeader::from_object(object.cast()))
}

pub unsafe fn get_named_edge(entry: Ptr<HeapEntry>, name: Ptr<i8>) -> Ptr<HeapGraphEdge> {
    let mut i: i32 = 0;
    while i < entry.children_count() {
        let edge = entry.child(i);
        match edge.type_() {
            HeapGraphEdgeType::ContextVariable
            | HeapGraphEdgeType::Property
            | HeapGraphEdgeType::Internal
            | HeapGraphEdgeType::Shortcut
            | HeapGraphEdgeType::Weak => {
                if !edge.name().is_null() && strcmp(edge.name().raw(), name.raw()) == 0 {
                    return edge;
                }
            }
            HeapGraphEdgeType::Element | HeapGraphEdgeType::Hidden => {}
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn find_first_edge_to(from: Ptr<HeapEntry>, to: Ptr<HeapEntry>) -> Ptr<HeapGraphEdge> {
    let mut i: i32 = 0;
    while i < from.children_count() {
        let edge = from.child(i);
        if edge.to() == to {
            return edge;
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn is_retained_by_cpp_stack_root(snapshot: Ptr<HeapSnapshot>, entry: Ptr<HeapEntry>) -> bool {
    let stack_roots_entry =
        get_entry_by_name(snapshot, c"C++ native stack roots".p(), optional_2::from_nullopt_t(NULLOPT));
    !stack_roots_entry.is_null() && !find_first_edge_to(stack_roots_entry, entry).is_null()
}

pub unsafe fn get_entry_by_name(
    snapshot: Ptr<HeapSnapshot>,
    name: Ptr<i8>,
    type_: optional_2<HeapEntryType>,
) -> Ptr<HeapEntry> {
    let range = snapshot.entries_mut();
    let begin = range.begin_mut::<12>();
    let end = range.end_mut::<12>();
    while !eq(begin, end) {
        let entry = begin.deref();
        if strcmp(entry.name().raw(), name.raw()) == 0 && (!type_.has_value() || entry.type_() == *type_.value_mut()) {
            return entry;
        }
        begin.inc::<12>();
    }
    Ptr::null()
}

pub unsafe fn has_named_edge(entry: Ptr<HeapEntry>, name: Ptr<i8>) -> bool { !get_named_edge(entry, name).is_null() }

pub unsafe fn get_int_edge(node: Ptr<HeapEntry>, name: Ptr<i8>) -> optional_2<i32> {
    let edge = get_named_edge(node, name);
    if edge.is_null()
        || !matches!(edge.to().type_(), HeapEntryType::HeapNumber)
        || strcmp(c"int".as_ptr(), edge.to().name().raw()) != 0
    {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let value_edge = get_named_edge(edge.to(), c"value".p());
    if value_edge.is_null() || !matches!(value_edge.to().type_(), HeapEntryType::String) {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    optional_2::from_value(stoi(
        Ptr::to(&mut rt::scoped(string::with_value(value_edge.to().name(), rt::zeroed!(allocator<i8>))).0).raw(),
        ptr::null_mut(),
        10,
    ))
}

pub unsafe fn get_bool_edge(node: Ptr<HeapEntry>, name: Ptr<i8>) -> optional_2<bool> {
    let edge = get_named_edge(node, name);
    if edge.is_null()
        || !matches!(edge.to().type_(), HeapEntryType::HeapNumber)
        || strcmp(c"bool".as_ptr(), edge.to().name().raw()) != 0
    {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let value_edge = get_named_edge(edge.to(), c"value".p());
    if value_edge.is_null() || !matches!(value_edge.to().type_(), HeapEntryType::String) {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    let value_name = value_edge.to().name();
    if strcmp(value_name.raw(), c"true".as_ptr()) == 0 {
        return optional_2::from_value(true);
    }
    if strcmp(value_name.raw(), c"false".as_ptr()) == 0 {
        return optional_2::from_value(false);
    }
    optional_2::from_nullopt_t(NULLOPT)
}

pub unsafe fn get_entry_for_heap_object(
    isolate: Ptr<Isolate>,
    snapshot: Ptr<HeapSnapshot>,
    object: TaggedHeapObject,
) -> Ptr<HeapEntry> {
    get_entry_for_usize(isolate, snapshot, object.address())
}

pub unsafe fn get_entry_for_usize(isolate: Ptr<Isolate>, snapshot: Ptr<HeapSnapshot>, addr: usize) -> Ptr<HeapEntry> {
    let id = isolate.heap_mut().heap_profiler().heap_object_map().find_entry(addr);
    if id == HeapProfiler::UNKNOWN_OBJECT_ID {
        return Ptr::null();
    }
    snapshot.get_entry_by_id_mut(id)
}

pub unsafe fn get_entry_for_heap_object_header(
    isolate: Ptr<Isolate>,
    snapshot: Ptr<HeapSnapshot>,
    header: Ptr<HeapObjectHeader>,
) -> Ptr<HeapEntry> {
    let header_address = header.raw() as usize;
    get_entry_for_usize(isolate, snapshot, header_address)
}
