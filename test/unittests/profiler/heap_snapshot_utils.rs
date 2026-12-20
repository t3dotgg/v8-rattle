// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-utils.cc, test/unittests/profiler/heap-snapshot-utils.h

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_HeapEntry_f72d};
use crate::lib::string::basic_string;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::heap::Heap;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap, HeapSnapshot};
use crate::third_party::libc__::src::src::string::stoi;

pub unsafe fn GetNamedEdge(entry: *const HeapEntry, name: *const i8) -> *const HeapGraphEdge {
    let mut i: i32 = 0;
    while i < HeapEntry::children_count(entry) {
        let edge = HeapEntry::child_const(entry, i);
        match HeapGraphEdge::type_(edge) {
            HeapGraphEdge::kContextVariable
            | HeapGraphEdge::kProperty
            | HeapGraphEdge::kInternal
            | HeapGraphEdge::kShortcut
            | HeapGraphEdge::kWeak => {
                if !HeapGraphEdge::name(edge).is_null() && strcmp(HeapGraphEdge::name(edge), name) == 0 {
                    return edge;
                }
            }
            HeapGraphEdge::kElement | HeapGraphEdge::kHidden => {}
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<HeapGraphEdge>()
}

pub unsafe fn FindFirstEdgeTo(from: *const HeapEntry, to: *const HeapEntry) -> *const HeapGraphEdge {
    let mut i: i32 = 0;
    while i < HeapEntry::children_count(from) {
        let edge = HeapEntry::child_const(from, i);
        if HeapGraphEdge::to(edge) as *const HeapEntry == to {
            return edge;
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<HeapGraphEdge>()
}

pub unsafe fn IsRetainedByCppStackRoot(snapshot: *mut HeapSnapshot, entry: *const HeapEntry) -> bool {
    let stack_roots_entry = GetEntryByName(
        snapshot,
        c"C++ native stack roots".as_ptr(),
        __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    );
    !stack_roots_entry.is_null() && !FindFirstEdgeTo(stack_roots_entry, entry).is_null()
}

pub unsafe fn GetEntryByName(
    snapshot: *mut HeapSnapshot,
    name: *const i8,
    mut type_: __Cr_optional_15d95<u32>,
) -> *const HeapEntry {
    let range_1 = HeapSnapshot::entries(snapshot);
    let mut begin_1 = __Cr_deque_04573::<HeapEntry>::__Cr_begin_a401d::<12>(range_1);
    let end_1 = __Cr_deque_04573::<HeapEntry>::__Cr_end_062c3::<12>(range_1);
    while !__Cr_op_eq_T_T_4611b::<HeapEntry>(begin_1, end_1) {
        let entry = begin_1.op_deref() as *const HeapEntry;
        if strcmp(HeapEntry::name(entry), name) == 0
            && (!type_.base.base.base.base.base.__Cr_has_value_const_bef97()
                || HeapEntry::type_(entry) == *__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut type_))
        {
            return entry;
        }
        __deque_iterator_HeapEntry_f72d::__Cr_op_inc_f0405::<12>(&raw mut begin_1);
    }
    std::ptr::null::<HeapEntry>()
}

pub unsafe fn HasNamedEdge(entry: *const HeapEntry, name: *const i8) -> bool { !GetNamedEdge(entry, name).is_null() }

pub unsafe fn GetIntEdge(node: *const HeapEntry, name: *const i8) -> __Cr_optional_15d95<i32> {
    let edge = GetNamedEdge(node, name);
    if edge.is_null()
        || HeapEntry::type_(HeapGraphEdge::to(edge)) != HeapEntry::kHeapNumber
        || strcmp(c"int".as_ptr(), HeapEntry::name(HeapGraphEdge::to(edge))) != 0
    {
        return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
    }
    let value_edge = GetNamedEdge(HeapGraphEdge::to(edge), c"value".as_ptr());
    if value_edge.is_null() || HeapEntry::type_(HeapGraphEdge::to(value_edge)) != HeapEntry::kString {
        return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), HeapEntry::name(HeapGraphEdge::to(value_edge)), rt::zeroed!(allocator<i8>));
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(stoi(t_1.live(), std::ptr::null_mut::<usize>(), 10))
    }
}

pub unsafe fn GetBoolEdge(node: *const HeapEntry, name: *const i8) -> __Cr_optional_15d95<bool> {
    let edge = GetNamedEdge(node, name);
    if edge.is_null()
        || HeapEntry::type_(HeapGraphEdge::to(edge)) != HeapEntry::kHeapNumber
        || strcmp(c"bool".as_ptr(), HeapEntry::name(HeapGraphEdge::to(edge))) != 0
    {
        return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }
    let value_edge = GetNamedEdge(HeapGraphEdge::to(edge), c"value".as_ptr());
    if value_edge.is_null() || HeapEntry::type_(HeapGraphEdge::to(value_edge)) != HeapEntry::kString {
        return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }
    let value_name = HeapEntry::name(HeapGraphEdge::to(value_edge));
    if strcmp(value_name, c"true".as_ptr()) == 0 {
        return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true);
    }
    if strcmp(value_name, c"false".as_ptr()) == 0 {
        return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
    }
    __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt)
}

pub unsafe fn GetEntryFor_Tagged_HeapObject(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: Tagged_HeapObject,
) -> *const HeapEntry {
    GetEntryFor(isolate, snapshot, object.address())
}

pub unsafe fn GetEntryFor(isolate: *mut Isolate, snapshot: *mut HeapSnapshot, addr: usize) -> *const HeapEntry {
    let id =
        HeapObjectsMap::FindEntry(HeapProfiler::heap_object_map(Heap::heap_profiler(Isolate::heap(isolate))), addr);
    if id == crate::include::v8_profiler::HeapProfiler::kUnknownObjectId {
        return std::ptr::null::<HeapEntry>();
    }
    HeapSnapshot::GetEntryById(snapshot, id)
}

pub unsafe fn GetEntryFor_HeapObjectHeader_ref(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    header: *const HeapObjectHeader,
) -> *const HeapEntry {
    let header_address = header as *mut HeapObjectHeader as usize;
    GetEntryFor(isolate, snapshot, header_address)
}

pub unsafe fn GetEntryFor_T<T: Copy>(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const T,
) -> *const HeapEntry {
    GetEntryFor_HeapObjectHeader_ref(
        isolate,
        snapshot,
        HeapObjectHeader::internal_FromObject_void_ptr_b0838(object as *const rt::c_void),
    )
}
