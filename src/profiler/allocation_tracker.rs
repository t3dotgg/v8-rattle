// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/allocation-tracker.cc, src/profiler/allocation-tracker.h

use crate::include::v8_isolate;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::unordered_map;
use crate::lib::map::{MapConstIteratorRangeStack, MapIteratorRangeStack, MapRangeStack, eq, eq_tree_const_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::tree::TreeNodeRangeStack;
use crate::lib::unordered_map::UnorderedMapScriptData;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api::to_api_handle;
use crate::src::base::hashing::hash32;
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, HashMap,
    TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::AllocationType;
use crate::src::debug::debug_interface::Script;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::script;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_function, is_name, is_script_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::profiler::heap_snapshot_generator::{HeapObjectsMap, IsNativeObject, MarkEntryAccessed};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::utils::utils::print_f;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTraceNode {
    pub tree: *mut AllocationTraceTree,
    pub function_info_index: u32,
    pub total_size: u32,
    pub allocation_count: u32,
    pub id: u32,
    pub children: vector<*mut AllocationTraceNode, allocator<*mut AllocationTraceNode>>,
}

impl AllocationTraceNode {
    #[inline]
    pub unsafe fn function_info_index(this: *const Self) -> u32 { (*this).function_info_index }

    #[inline]
    pub unsafe fn allocation_size(this: *const Self) -> u32 { (*this).total_size }

    #[inline]
    pub unsafe fn allocation_count(this: *const Self) -> u32 { (*this).allocation_count }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const vector<*mut Self, allocator<*mut Self>> {
        &raw const (*this).children
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTraceTree {
    pub next_node_id: u32,
    pub root: AllocationTraceNode,
}

impl AllocationTraceTree {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationTraceNode::destroy(&raw mut (*this).root); }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut AllocationTraceNode { &raw mut (*this).root }

    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        let v = (*this).next_node_id;
        (*this).next_node_id = v.wrapping_add(1);
        v
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToTraceMap {
    pub ranges: MapRangeStack,
}

impl AddressToTraceMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { MapRangeStack::construct(&raw mut (*this).ranges); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapRangeStack::destroy_2::<allocator<TreeNodeRangeStack>>(&raw mut (*this).ranges);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeStack {
    pub start: usize,
    pub trace_node_id: u32,
}

impl RangeStack {
    #[inline]
    pub unsafe fn new(start: usize, node_id: u32) -> Self { Self { start, trace_node_id: node_id } }
}

impl AddressToTraceMap {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { MapRangeStack::size(&raw const (*this).ranges) }
}

impl rt::Destroy for AddressToTraceMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddressToTraceMap) { AddressToTraceMap::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTracker {
    pub ids: *mut HeapObjectsMap,
    pub names: *mut StringsStorage,
    pub trace_tree: AllocationTraceTree,
    pub allocation_trace_buffer: [u32; AllocationTracker::MAX_ALLOCATION_TRACE_LENGTH as usize],
    pub function_info_list: vector<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>,
    pub id_to_function_info_index: HashMap,
    pub info_index_for_other_state: u32,
    pub address_to_trace: AddressToTraceMap,
    pub scripts_data_map: UnorderedMapScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTrackerFunctionInfo {
    pub name: *const i8,
    pub function_id: u32,
    pub script_name: *const i8,
    pub script_id: i32,
    pub start_position: i32,
    pub line: i32,
    pub column: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTrackerScriptData {
    pub script: Global<Script>,
    pub script_id: i32,
    pub line_ends: SmallVector<i32, 32>,
    pub tracker: *mut AllocationTracker,
}

impl AllocationTrackerScriptData {
    #[inline]
    pub unsafe fn line_ends(this: *mut Self) -> *mut SmallVector<i32, 32> { &raw mut (*this).line_ends }
}

impl AllocationTracker {
    #[inline]
    pub unsafe fn trace_tree(this: *mut Self) -> *mut AllocationTraceTree { &raw mut (*this).trace_tree }

    #[inline]
    pub unsafe fn function_info_list(
        this: *const Self,
    ) -> *const vector<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>> {
        &raw const (*this).function_info_list
    }

    #[inline]
    pub unsafe fn address_to_trace(this: *mut Self) -> *mut AddressToTraceMap { &raw mut (*this).address_to_trace }

    pub const MAX_ALLOCATION_TRACE_LENGTH: i32 = 64;
}

impl AllocationTraceNode {
    pub unsafe fn construct(this: *mut Self, tree: *mut AllocationTraceTree, function_info_index: u32) {
        (*this).tree = tree;
        (*this).function_info_index = function_info_index;
        (*this).total_size = 0;
        (*this).allocation_count = 0;
        (*this).id = AllocationTraceTree::next_node_id(tree);
        (*this).children = vector::<*mut Self, allocator<*mut Self>>::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        for node in rt::values(
            vector::<*mut Self, allocator<*mut Self>>::begin_mut(&raw mut (*this).children).__i,
            vector::<*mut Self, allocator<*mut Self>>::end_mut(&raw mut (*this).children).__i,
        ) {
            if !node.is_null() {
                Self::destroy(node);
                rt::operator_delete(node as *mut rt::c_void);
            }
        }
        vector::<*mut Self, allocator<*mut Self>>::destroy(&raw mut (*this).children);
    }

    pub unsafe fn find_child(this: *mut Self, function_info_index: u32) -> *mut Self {
        for node in rt::values(
            vector::<*mut Self, allocator<*mut Self>>::begin_mut(&raw mut (*this).children).__i,
            vector::<*mut Self, allocator<*mut Self>>::end_mut(&raw mut (*this).children).__i,
        ) {
            if Self::function_info_index(node) == function_info_index {
                return node;
            }
        }
        std::ptr::null_mut::<Self>()
    }

    pub unsafe fn find_or_add_child(this: *mut Self, function_info_index: u32) -> *mut Self {
        let mut child = Self::find_child(this, function_info_index);
        if child.is_null() {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p, (*this).tree, function_info_index);
            child = p;
            vector::<*mut Self, allocator<*mut Self>>::push_back_copy(&raw mut (*this).children, child);
        }
        child
    }

    pub unsafe fn add_allocation(this: *mut Self, size: u32) {
        (*this).total_size = (*this).total_size.wrapping_add(size);
        (*this).allocation_count = (*this).allocation_count.wrapping_add(1);
    }

    pub unsafe fn print(this: *mut Self, mut indent: i32, tracker: *mut AllocationTracker) {
        OS::print(
            c"%10u %10u %*c".as_ptr(),
            rt::va!((*this).total_size, (*this).allocation_count, indent, b' ' as i32),
        );
        if !tracker.is_null() {
            let info =
                *vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::index(
                    AllocationTracker::function_info_list(tracker),
                    (*this).function_info_index as usize,
                );
            OS::print(c"%s #%u".as_ptr(), rt::va!((*info).name, (*this).id));
        } else {
            OS::print(c"%u #%u".as_ptr(), rt::va!((*this).function_info_index, (*this).id));
        }
        OS::print(c"\n".as_ptr(), rt::va!());
        indent = indent.wrapping_add(2);
        for node in rt::values(
            vector::<*mut Self, allocator<*mut Self>>::begin_mut(&raw mut (*this).children).__i,
            vector::<*mut Self, allocator<*mut Self>>::end_mut(&raw mut (*this).children).__i,
        ) {
            Self::print(node, indent, tracker);
        }
    }
}

impl AllocationTraceTree {
    pub unsafe fn construct(this: *mut Self) {
        (*this).next_node_id = 1;
        AllocationTraceNode::construct(&raw mut (*this).root, this, 0);
    }

    pub unsafe fn add_path_from_end(this: *mut Self, path: ConstVector<u32>) -> *mut AllocationTraceNode {
        let mut node = Self::root(this);
        let mut entry = path.begin().offset(path.length() as isize).sub(1);
        while entry != path.begin().sub(1) {
            node = AllocationTraceNode::find_or_add_child(node, *entry);
            entry = entry.sub(1);
        }
        node
    }

    pub unsafe fn print(this: *mut Self, tracker: *mut AllocationTracker) {
        OS::print(c"[AllocationTraceTree:]\n".as_ptr(), rt::va!());
        OS::print(c"Total size | Allocation count | Function id | id\n".as_ptr(), rt::va!());
        AllocationTraceNode::print(Self::root(this), 0, tracker);
    }
}

impl AllocationTrackerFunctionInfo {
    pub unsafe fn construct(this: *mut Self) {
        (*this).name = rt::EMPTY.as_ptr();
        (*this).function_id = 0;
        (*this).script_name = rt::EMPTY.as_ptr();
        (*this).script_id = 0;
        (*this).start_position = -1;
        (*this).line = -1;
        (*this).column = -1;
    }
}

impl AddressToTraceMap {
    pub unsafe fn add_range(this: *mut Self, start: usize, size: i32, trace_node_id: u32) {
        let end = start.wrapping_add(size as usize);
        Self::remove_range(this, start, end);
        let new_range = RangeStack::new(start, trace_node_id);
        MapRangeStack::insert(&raw mut (*this).ranges, &mut pair::<usize, RangeStack>::with_u1(end, new_range));
    }

    pub unsafe fn get_trace_node_id(this: *mut Self, addr: usize) -> u32 {
        let it = MapConstIteratorRangeStack::from___value_type_tree_iterator(MapRangeStack::upper_bound_mut_usize(
            &raw mut (*this).ranges,
            &raw const addr,
        ));
        if eq_tree_const_iterator::<usize, RangeStack, TreeNodeRangeStack>(
            it,
            MapConstIteratorRangeStack::from___value_type_tree_iterator(MapRangeStack::end_mut(
                &raw mut (*this).ranges,
            )),
        ) {
            return 0;
        }
        if (*MapConstIteratorRangeStack::arrow(&raw const it)).second.start <= addr {
            return (*MapConstIteratorRangeStack::arrow(&raw const it)).second.trace_node_id;
        }
        0
    }

    pub unsafe fn move_object(this: *mut Self, from: usize, to: usize, size: i32) {
        let trace_node_id = Self::get_trace_node_id(this, from);
        if trace_node_id == 0 {
            return;
        }
        Self::remove_range(this, from, from.wrapping_add(size as usize));
        Self::add_range(this, to, size, trace_node_id);
    }

    pub unsafe fn clear(this: *mut Self) { MapRangeStack::clear_2(&raw mut (*this).ranges); }

    pub unsafe fn print(this: *mut Self) {
        print_f(c"[AddressToTraceMap (%zu): \n".as_ptr(), rt::va!(MapRangeStack::size(&raw const (*this).ranges)));
        let mut it = MapRangeStack::begin_mut(&raw mut (*this).ranges);
        while ne::<usize, RangeStack, TreeNodeRangeStack>(it, MapRangeStack::end_mut(&raw mut (*this).ranges)) {
            print_f(
                c"[%p - %p] => %u\n".as_ptr(),
                rt::va!(
                    (*MapIteratorRangeStack::arrow(&raw const it)).second.start as *mut rt::c_void,
                    (*MapIteratorRangeStack::arrow(&raw const it)).first as *mut rt::c_void,
                    (*MapIteratorRangeStack::arrow(&raw const it)).second.trace_node_id
                ),
            );
            MapIteratorRangeStack::inc(&raw mut it);
        }
        print_f(c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn remove_range(this: *mut Self, start: usize, end: usize) {
        let mut it = MapRangeStack::upper_bound_mut_usize(&raw mut (*this).ranges, &raw const start);
        if eq::<usize, RangeStack, TreeNodeRangeStack>(it, MapRangeStack::end_mut(&raw mut (*this).ranges)) {
            return;
        }
        let mut prev_range = RangeStack::new(0, 0);
        let to_remove_begin = it;
        if (*MapIteratorRangeStack::arrow(&raw const it)).second.start < start {
            prev_range = (*MapIteratorRangeStack::arrow(&raw const it)).second;
        }
        loop {
            if (*MapIteratorRangeStack::arrow(&raw const it)).first > end {
                if (*MapIteratorRangeStack::arrow(&raw const it)).second.start < end {
                    (*MapIteratorRangeStack::arrow(&raw const it)).second.start = end;
                }
                break;
            }
            MapIteratorRangeStack::inc(&raw mut it);
            if !ne::<usize, RangeStack, TreeNodeRangeStack>(it, MapRangeStack::end_mut(&raw mut (*this).ranges)) {
                break;
            }
        }
        MapRangeStack::erase_with_l::<allocator<TreeNodeRangeStack>>(
            &raw mut (*this).ranges,
            MapConstIteratorRangeStack::from___value_type_tree_iterator(to_remove_begin),
            MapConstIteratorRangeStack::from___value_type_tree_iterator(it),
        );
        if prev_range.start != 0 {
            MapRangeStack::insert(&raw mut (*this).ranges, &mut pair::<usize, RangeStack>::with_u1(start, prev_range));
        }
    }
}

impl AllocationTracker {
    pub unsafe fn construct(this: *mut Self, ids: *mut HeapObjectsMap, names: *mut StringsStorage) {
        (*this).ids = ids;
        (*this).names = names;
        AllocationTraceTree::construct(&raw mut (*this).trace_tree);
        (*this).function_info_list =
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::new();
        HashMap::construct(
            &raw mut (*this).id_to_function_info_index,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).info_index_for_other_state = 0;
        AddressToTraceMap::construct(&raw mut (*this).address_to_trace);
        (*this).scripts_data_map = UnorderedMapScriptData::new();
        let info = rt::operator_new(size_of::<AllocationTrackerFunctionInfo>()) as *mut AllocationTrackerFunctionInfo;
        AllocationTrackerFunctionInfo::construct(info);
        (*info).name = c"(root)".as_ptr();
        vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::push_back_copy(
            &raw mut (*this).function_info_list,
            info,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        for info in rt::values(
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::begin_mut(
                &raw mut (*this).function_info_list,
            )
            .__i,
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::end_mut(
                &raw mut (*this).function_info_list,
            )
            .__i,
        ) {
            if !info.is_null() {
                rt::operator_delete(info as *mut rt::c_void);
            }
        }
        UnorderedMapScriptData::destroy_2(&raw mut (*this).scripts_data_map);
        AddressToTraceMap::destroy(&raw mut (*this).address_to_trace);
        HashMap::destroy(&raw mut (*this).id_to_function_info_index);
        vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::destroy(
            &raw mut (*this).function_info_list,
        );
        AllocationTraceTree::destroy(&raw mut (*this).trace_tree);
    }
}

rt::forward!(AllocationTracker as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl AllocationTracker {
    pub unsafe fn allocation_event(this: *mut Self, addr: usize, size: i32) {
        let no_gc = DisallowGarbageCollection::new();
        let heap = HeapObjectsMap::heap((*this).ids);
        // Mark the new block as FreeSpace to make sure the heap is iterable
        // while we are capturing stack trace.
        Heap::create_filler_object_at(
            heap,
            addr,
            size,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        let isolate = Isolate::from_heap(heap);
        let mut length: i32 = 0;
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        while !JavaScriptStackFrameIterator::done(it) && length < Self::MAX_ALLOCATION_TRACE_LENGTH {
            let frame = JavaScriptStackFrameIterator::frame(it);
            // During deoptimization, some closures on the stack may not have been
            // materialized yet. Skip them.
            if !is_js_function(JavaScriptFrame::unchecked_function(frame)) {
                JavaScriptStackFrameIterator::advance(it);
                continue;
            }
            let shared = JSFunction::shared(JavaScriptFrame::function(frame).arrow());
            let id = HeapObjectsMap::find_or_add_entry(
                (*this).ids,
                shared.base.address(),
                HeapObject::size(shared.arrow() as *const HeapObject) as u32,
                MarkEntryAccessed::No,
                IsNativeObject::No,
            );
            *(&raw mut (*this).allocation_trace_buffer as *mut u32).offset({
                let v = length;
                length += 1;
                v
            } as isize) = Self::add_function_info(this, shared, id, isolate, &raw const no_gc);
            JavaScriptStackFrameIterator::advance(it);
        }
        if length == 0 {
            let index = Self::function_info_index_for_vm_state(this, Isolate::current_vm_state(isolate));
            if index != 0 {
                let v = length;
                length += 1;
                *(&raw mut (*this).allocation_trace_buffer as *mut u32).offset(v as isize) = index;
            }
        }
        let top_node = AllocationTraceTree::add_path_from_end(
            &raw mut (*this).trace_tree,
            Vector::<u32>::with_data(&raw mut (*this).allocation_trace_buffer as *mut u32, length as usize)
                .to_u32_vector(),
        );
        AllocationTraceNode::add_allocation(top_node, size as u32);
        AddressToTraceMap::add_range(&raw mut (*this).address_to_trace, addr, size, AllocationTraceNode::id(top_node));
    }
}

pub unsafe fn snapshot_object_id_hash(id: u32) -> u32 { hash32(id) }

impl AllocationTrackerScriptData {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        script: Tagged<script::Script>,
        isolate: *mut Isolate,
        tracker: *mut AllocationTracker,
        no_gc: *const DisallowGarbageCollection,
    ) {
        (*this).script = Global::<Script>::new();
        (*this).script_id = script::Script::id(script.arrow());
        script::Script::get_line_ends(&raw mut (*this).line_ends, script.arrow(), no_gc);
        (*this).tracker = tracker;
        let script_direct_handle = DirectHandle::<script::Script>::with_object(script, isolate);
        let local_script =
            to_api_handle::<Script>(DirectHandle::<Object>::from_direct_handle_script(script_direct_handle));
        PersistentBase::<Script>::reset_with_isolate(
            &raw mut (*this).script.base,
            isolate as *mut v8_isolate::Isolate,
            &raw const local_script,
        );
        PersistentBase::<Script>::set_weak_with_parameter::<Self>(
            &raw mut (*this).script.base,
            this,
            Some(Self::handle_weak_script),
            WeakCallbackType::Parameter,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).script.base.base.is_empty() {
            PersistentBase::<Script>::clear_weak(&raw mut (*this).script.base);
        }
        <SmallVector<i32, 32>>::destroy(&raw mut (*this).line_ends);
        Global::<Script>::destroy(&raw mut (*this).script);
    }
}

rt::forward!(AllocationTrackerScriptData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(not(feature = "libv8.so"))]
impl AllocationTrackerScriptData {
    pub unsafe fn handle_weak_script(data: *const WeakCallbackInfo<Self>) {
        let script_data = <WeakCallbackInfo<Self>>::get_parameter(data);
        PersistentBase::<Script>::clear_weak(&raw mut (*script_data).script.base);
        PersistentBase::<Script>::reset(&raw mut (*script_data).script.base);
        UnorderedMapScriptData::erase_k(
            &raw mut (*(*script_data).tracker).scripts_data_map,
            &raw const (*script_data).script_id,
        );
    }
}

impl AllocationTracker {
    pub unsafe fn get_or_create_line_ends(
        this: *mut Self,
        mut script: Tagged<script::Script>,
        mut isolate: *mut Isolate,
        no_gc: *const DisallowGarbageCollection,
    ) -> *mut SmallVector<i32, 32> {
        let it =
            UnorderedMapScriptData::find_mut(&raw mut (*this).scripts_data_map, &script::Script::id(script.arrow()));
        if unordered_map::eq::<i32, AllocationTrackerScriptData>(
            it,
            UnorderedMapScriptData::end_mut(&raw mut (*this).scripts_data_map),
        ) {
            let inserted = UnorderedMapScriptData::try_emplace_move(
                &raw mut (*this).scripts_data_map,
                &mut script::Script::id(script.arrow()),
                &raw mut script,
                &raw mut isolate,
                &mut { this },
                no_gc,
            );
            check!(inserted.second, c"inserted.second");
            AllocationTrackerScriptData::line_ends(&raw mut (*inserted.first.arrow()).second)
        } else {
            AllocationTrackerScriptData::line_ends(&raw mut (*it.arrow()).second)
        }
    }

    pub unsafe fn get_script_position_info(
        this: *mut Self,
        script: Tagged<script::Script>,
        isolate: *mut Isolate,
        start: i32,
        no_gc: *const DisallowGarbageCollection,
    ) -> ScriptPositionInfo {
        let mut position_info = ScriptPositionInfo::new();
        if script::Script::has_line_ends(script.arrow()) {
            script::Script::get_position_info(script.arrow(), start, &raw mut position_info, OffsetFlag::WithOffset);
        } else {
            script::Script::get_position_info_with_line_ends(
                script.arrow(),
                start,
                &raw mut position_info,
                Self::get_or_create_line_ends(this, script, isolate, no_gc),
                OffsetFlag::WithOffset,
            );
        }
        position_info
    }

    pub unsafe fn add_function_info(
        this: *mut Self,
        shared: Tagged<SharedFunctionInfo>,
        id: u32,
        isolate: *mut Isolate,
        no_gc: *const DisallowGarbageCollection,
    ) -> u32 {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &raw mut (*this).id_to_function_info_index.base,
            &(id as usize as *mut rt::c_void),
            snapshot_object_id_hash(id),
        );
        if (*entry).value.is_null() {
            let info =
                rt::operator_new(size_of::<AllocationTrackerFunctionInfo>()) as *mut AllocationTrackerFunctionInfo;
            AllocationTrackerFunctionInfo::construct(info);
            (*info).name = StringsStorage::get_copy(
                (*this).names,
                rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow())).0.get(),
            );
            (*info).function_id = id;
            if is_script_heap_object(SharedFunctionInfo::script(shared.arrow())) {
                let script = cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
                    SharedFunctionInfo::script(shared.arrow()),
                );
                if is_name(script::Script::name(script.arrow())) {
                    let name = cast::<TaggedObject, Tagged<Name>, Name, Object>(script::Script::name(script.arrow()));
                    (*info).script_name = StringsStorage::get_name((*this).names, name);
                }
                (*info).script_id = script::Script::id(script.arrow());
                (*info).start_position = SharedFunctionInfo::start_position(shared.arrow());
                let position_info =
                    Self::get_script_position_info(this, script, isolate, (*info).start_position, no_gc);
                (*info).line = position_info.line;
                (*info).column = position_info.column;
            }
            (*entry).value =
                vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::size(
                    &raw const (*this).function_info_list,
                ) as *mut rt::c_void;
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::push_back_copy(
                &raw mut (*this).function_info_list,
                info,
            );
        }
        (*entry).value as usize as u32
    }

    pub unsafe fn function_info_index_for_vm_state(this: *mut Self, state: StateTag) -> u32 {
        if !matches!(state, StateTag::OTHER) {
            return 0;
        }
        if (*this).info_index_for_other_state == 0 {
            let info =
                rt::operator_new(size_of::<AllocationTrackerFunctionInfo>()) as *mut AllocationTrackerFunctionInfo;
            AllocationTrackerFunctionInfo::construct(info);
            (*info).name = c"(V8 API)".as_ptr();
            (*this).info_index_for_other_state = vector::<
                *mut AllocationTrackerFunctionInfo,
                allocator<*mut AllocationTrackerFunctionInfo>,
            >::size(&raw const (*this).function_info_list) as u32;
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::push_back_copy(
                &raw mut (*this).function_info_list,
                info,
            );
        }
        (*this).info_index_for_other_state
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/allocation_tracker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
