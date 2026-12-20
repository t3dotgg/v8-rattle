// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-utils.cc, test/unittests/profiler/heap-snapshot-utils.h

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Type_c62f1, optional_bool};
use crate::src::copies::lib::deque::{
    __deque_iterator_HeapEntry_f72d, deque_HeapEntry, op_eq___deque_iterator_HeapEntry_f72d_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::heap::Heap;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap, HeapSnapshot};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    EphemeronContainerBacking, EphemeronKey, EphemeronValue, GCed, GCedWithWeakMember,
};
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
    let stack_roots_entry =
        GetEntryByName(snapshot, c"C++ native stack roots".as_ptr(), __Cr_optional_Type_c62f1::new_nullopt_t(nullopt));
    !stack_roots_entry.is_null() && !FindFirstEdgeTo(stack_roots_entry, entry).is_null()
}

pub unsafe fn GetEntryByName(
    snapshot: *mut HeapSnapshot,
    name: *const i8,
    mut type_: __Cr_optional_Type_c62f1,
) -> *const HeapEntry {
    let range_1: *mut deque_HeapEntry = HeapSnapshot::entries(snapshot);
    let mut begin_1 = deque_HeapEntry::begin(range_1);
    let end_1 = deque_HeapEntry::end(range_1);
    while !op_eq___deque_iterator_HeapEntry_f72d_ref(begin_1, end_1) {
        let entry: *const HeapEntry = begin_1.op_deref();
        if strcmp(HeapEntry::name(entry), name) == 0
            && (!type_.base.base.base.base.base.has_value()
                || HeapEntry::type_(entry) as i32 == *__Cr_optional_Type_c62f1::value(&raw mut type_) as i32)
        {
            return entry;
        }
        __deque_iterator_HeapEntry_f72d::op_inc(&raw mut begin_1);
    }
    std::ptr::null::<HeapEntry>()
}

pub unsafe fn HasNamedEdge(entry: *const HeapEntry, name: *const i8) -> bool { !GetNamedEdge(entry, name).is_null() }

pub unsafe fn GetIntEdge(node: *const HeapEntry, name: *const i8) -> optional_i32 {
    let edge = GetNamedEdge(node, name);
    if edge.is_null()
        || HeapEntry::type_(HeapGraphEdge::to(edge)) as i32 != HeapEntry::kHeapNumber as i32
        || strcmp(c"int".as_ptr(), HeapEntry::name(HeapGraphEdge::to(edge))) != 0
    {
        return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
    }
    let value_edge = GetNamedEdge(HeapGraphEdge::to(edge), c"value".as_ptr());
    if value_edge.is_null() || HeapEntry::type_(HeapGraphEdge::to(value_edge)) as i32 != HeapEntry::kString as i32 {
        return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
    }
    {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), HeapEntry::name(HeapGraphEdge::to(value_edge)), rt::zeroed!(allocator_i8));
        optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(stoi(t_1.live(), std::ptr::null_mut::<usize>(), 10))
    }
}

pub unsafe fn GetBoolEdge(node: *const HeapEntry, name: *const i8) -> optional_bool {
    let edge = GetNamedEdge(node, name);
    if edge.is_null()
        || HeapEntry::type_(HeapGraphEdge::to(edge)) as i32 != HeapEntry::kHeapNumber as i32
        || strcmp(c"bool".as_ptr(), HeapEntry::name(HeapGraphEdge::to(edge))) != 0
    {
        return optional_bool::new_nullopt_t(nullopt);
    }
    let value_edge = GetNamedEdge(HeapGraphEdge::to(edge), c"value".as_ptr());
    if value_edge.is_null() || HeapEntry::type_(HeapGraphEdge::to(value_edge)) as i32 != HeapEntry::kString as i32 {
        return optional_bool::new_nullopt_t(nullopt);
    }
    let value_name = HeapEntry::name(HeapGraphEdge::to(value_edge));
    if strcmp(value_name, c"true".as_ptr()) == 0 {
        return optional_bool::new_bool_0(true);
    }
    if strcmp(value_name, c"false".as_ptr()) == 0 {
        return optional_bool::new_bool_0(false);
    }
    optional_bool::new_nullopt_t(nullopt)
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

pub unsafe fn GetEntryFor_GCed(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const GCed,
) -> *const HeapEntry {
    GetEntryFor_HeapObjectHeader_ref(
        isolate,
        snapshot,
        HeapObjectHeader::internal_FromObject_void_ptr_b0838(object as *const rt::c_void),
    )
}

pub unsafe fn GetEntryFor_EphemeronContainerBacking(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const EphemeronContainerBacking,
) -> *const HeapEntry {
    GetEntryFor_HeapObjectHeader_ref(
        isolate,
        snapshot,
        HeapObjectHeader::internal_FromObject_void_ptr_b0838(object as *const rt::c_void),
    )
}

pub unsafe fn GetEntryFor_EphemeronKey(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const EphemeronKey,
) -> *const HeapEntry {
    GetEntryFor_HeapObjectHeader_ref(
        isolate,
        snapshot,
        HeapObjectHeader::internal_FromObject_void_ptr_b0838(object as *const rt::c_void),
    )
}

pub unsafe fn GetEntryFor_EphemeronValue(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const EphemeronValue,
) -> *const HeapEntry {
    GetEntryFor_HeapObjectHeader_ref(
        isolate,
        snapshot,
        HeapObjectHeader::internal_FromObject_void_ptr_b0838(object as *const rt::c_void),
    )
}

pub unsafe fn GetEntryFor_GCedWithWeakMember(
    isolate: *mut Isolate,
    snapshot: *mut HeapSnapshot,
    object: *const GCedWithWeakMember,
) -> *const HeapEntry {
    GetEntryFor_HeapObjectHeader_ref(
        isolate,
        snapshot,
        HeapObjectHeader::internal_FromObject_void_ptr_b0838(object as *const rt::c_void),
    )
}
