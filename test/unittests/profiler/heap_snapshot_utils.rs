// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-utils.cc, test/unittests/profiler/heap-snapshot-utils.h

use crate::imports::strcmp;
use crate::include::v8_profiler;
use crate::lib::deque::{DequeIteratorHeapEntryRef, deque, eq};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::heap::Heap;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType, HeapObjectsMap, HeapSnapshot,
};
use crate::third_party::libc__::src::src::string::stoi;

pub unsafe fn get_entry_for<T: Copy>(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const T,
) -> *const HeapEntry {
    get_entry_for_heap_object_header(isolate, snapshot, HeapObjectHeader::from_object_2(object as *const rt::c_void))
}

pub unsafe fn get_named_edge(entry: *const HeapEntry, name: *const i8) -> *const HeapGraphEdge {
    let mut i: i32 = 0;
    while i < HeapEntry::children_count(entry) {
        let edge = HeapEntry::child_const(entry, i);
        match HeapGraphEdge::type_(edge) {
            HeapGraphEdgeType::ContextVariable
            | HeapGraphEdgeType::Property
            | HeapGraphEdgeType::Internal
            | HeapGraphEdgeType::Shortcut
            | HeapGraphEdgeType::Weak => {
                if !HeapGraphEdge::name(edge).is_null() && strcmp(HeapGraphEdge::name(edge), name) == 0 {
                    return edge;
                }
            }
            HeapGraphEdgeType::Element | HeapGraphEdgeType::Hidden => {}
        }
        i += 1;
    }
    std::ptr::null::<HeapGraphEdge>()
}

pub unsafe fn find_first_edge_to(from: *const HeapEntry, to: *const HeapEntry) -> *const HeapGraphEdge {
    let mut i: i32 = 0;
    while i < HeapEntry::children_count(from) {
        let edge = HeapEntry::child_const(from, i);
        if HeapGraphEdge::to(edge) as *const HeapEntry == to {
            return edge;
        }
        i += 1;
    }
    std::ptr::null::<HeapGraphEdge>()
}

pub unsafe fn is_retained_by_cpp_stack_root(snapshot: *mut HeapSnapshot, entry: *const HeapEntry) -> bool {
    let stack_roots_entry = get_entry_by_name(
        snapshot,
        c"C++ native stack roots".as_ptr(),
        optional::<HeapEntryType>::from_nullopt_t_heap_entry_type(NULLOPT),
    );
    !stack_roots_entry.is_null() && !find_first_edge_to(stack_roots_entry, entry).is_null()
}

pub unsafe fn get_entry_by_name(
    snapshot: *mut HeapSnapshot,
    name: *const i8,
    mut type_: optional<HeapEntryType>,
) -> *const HeapEntry {
    let range = HeapSnapshot::entries(snapshot);
    let mut begin = deque::<HeapEntry>::begin::<12>(range);
    let end = deque::<HeapEntry>::end::<12>(range);
    while !eq::<HeapEntry>(begin, end) {
        let entry = begin.deref() as *const HeapEntry;
        if strcmp(HeapEntry::name(entry), name) == 0
            && (!type_.base.base.base.base.base.has_value()
                || HeapEntry::type_(entry) == *optional::<HeapEntryType>::value_mut(&raw mut type_))
        {
            return entry;
        }
        DequeIteratorHeapEntryRef::inc::<12>(&raw mut begin);
    }
    std::ptr::null::<HeapEntry>()
}

pub unsafe fn has_named_edge(entry: *const HeapEntry, name: *const i8) -> bool {
    !get_named_edge(entry, name).is_null()
}

pub unsafe fn get_int_edge(node: *const HeapEntry, name: *const i8) -> optional<i32> {
    let edge = get_named_edge(node, name);
    if edge.is_null()
        || !matches!(HeapEntry::type_(HeapGraphEdge::to(edge)), HeapEntryType::HeapNumber)
        || strcmp(c"int".as_ptr(), HeapEntry::name(HeapGraphEdge::to(edge))) != 0
    {
        return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    let value_edge = get_named_edge(HeapGraphEdge::to(edge), c"value".as_ptr());
    if value_edge.is_null() || !matches!(HeapEntry::type_(HeapGraphEdge::to(value_edge)), HeapEntryType::String) {
        return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            HeapEntry::name(HeapGraphEdge::to(value_edge)),
            rt::zeroed!(allocator<i8>),
        );
        optional::<i32>::from_v(stoi(t.live(), std::ptr::null_mut::<usize>(), 10))
    }
}

pub unsafe fn get_bool_edge(node: *const HeapEntry, name: *const i8) -> optional<bool> {
    let edge = get_named_edge(node, name);
    if edge.is_null()
        || !matches!(HeapEntry::type_(HeapGraphEdge::to(edge)), HeapEntryType::HeapNumber)
        || strcmp(c"bool".as_ptr(), HeapEntry::name(HeapGraphEdge::to(edge))) != 0
    {
        return optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }
    let value_edge = get_named_edge(HeapGraphEdge::to(edge), c"value".as_ptr());
    if value_edge.is_null() || !matches!(HeapEntry::type_(HeapGraphEdge::to(value_edge)), HeapEntryType::String) {
        return optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }
    let value_name = HeapEntry::name(HeapGraphEdge::to(value_edge));
    if strcmp(value_name, c"true".as_ptr()) == 0 {
        return optional::from_v(true);
    }
    if strcmp(value_name, c"false".as_ptr()) == 0 {
        return optional::from_v(false);
    }
    optional::<bool>::from_nullopt_t_bool(NULLOPT)
}

pub unsafe fn get_entry_for_heap_object(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: TaggedHeapObject,
) -> *const HeapEntry {
    get_entry_for_usize(isolate, snapshot, object.address())
}

pub unsafe fn get_entry_for_usize(isolate: *mut Isolate, snapshot: *mut HeapSnapshot, addr: usize) -> *const HeapEntry {
    let id =
        HeapObjectsMap::find_entry(HeapProfiler::heap_object_map(Heap::heap_profiler(Isolate::heap(isolate))), addr);
    if id == v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID {
        return std::ptr::null::<HeapEntry>();
    }
    HeapSnapshot::get_entry_by_id_mut(snapshot, id)
}

pub unsafe fn get_entry_for_heap_object_header(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    header: *const HeapObjectHeader,
) -> *const HeapEntry {
    let header_address = header as *mut HeapObjectHeader as usize;
    get_entry_for_usize(isolate, snapshot, header_address)
}
