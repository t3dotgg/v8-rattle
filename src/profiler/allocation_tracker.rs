// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/allocation-tracker.cc, src/profiler/allocation-tracker.h

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::unordered_map;
use crate::lib::map::{MapConstIteratorRangeStack, MapRangeStack, eq, eq_tree_const_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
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
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::debug::debug_interface::Script;
use crate::src::execution::frames::JavaScriptStackFrameIterator;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::script;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_function, is_name, is_script_heap_object};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::heap_snapshot_generator::{HeapObjectsMap, IsNativeObject, MarkEntryAccessed};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTraceNode {
    pub tree: Ptr<AllocationTraceTree>,
    pub function_info_index: u32,
    pub total_size: u32,
    pub allocation_count: u32,
    pub id: u32,
    pub children: vector<Ptr<AllocationTraceNode>, allocator<Ptr<AllocationTraceNode>>>,
}

impl AllocationTraceNode {
    #[inline]
    pub unsafe fn function_info_index(&self) -> u32 { self.function_info_index }

    #[inline]
    pub unsafe fn allocation_size(&self) -> u32 { self.total_size }

    #[inline]
    pub unsafe fn allocation_count(&self) -> u32 { self.allocation_count }

    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn children(&self) -> Ptr<vector<Ptr<Self>, allocator<Ptr<Self>>>> { self.children.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTraceTree {
    pub next_node_id: u32,
    pub root: AllocationTraceNode,
}

impl AllocationTraceTree {
    #[inline]
    pub unsafe fn destroy(&self) { self.root.destroy(); }

    #[inline]
    pub unsafe fn root(&self) -> Ptr<AllocationTraceNode> { self.root.p() }

    #[inline]
    pub unsafe fn next_node_id(&self) -> u32 {
        let v = self.next_node_id;
        self.m().next_node_id = v.wrapping_add(1);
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
    pub unsafe fn construct(&self) { self.ranges.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.ranges.destroy_3::<allocator<TreeNodeRangeStack>>(); }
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
    pub unsafe fn size(&self) -> usize { self.ranges.size() }
}

impl rt::Destroy for AddressToTraceMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddressToTraceMap) { AddressToTraceMap::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTracker {
    pub ids: Ptr<HeapObjectsMap>,
    pub names: Ptr<StringsStorage>,
    pub trace_tree: AllocationTraceTree,
    pub allocation_trace_buffer: [u32; AllocationTracker::MAX_ALLOCATION_TRACE_LENGTH as usize],
    pub function_info_list: vector<Ptr<AllocationTrackerFunctionInfo>, allocator<Ptr<AllocationTrackerFunctionInfo>>>,
    pub id_to_function_info_index: HashMap,
    pub info_index_for_other_state: u32,
    pub address_to_trace: AddressToTraceMap,
    pub scripts_data_map: UnorderedMapScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTrackerFunctionInfo {
    pub name: Ptr<i8>,
    pub function_id: u32,
    pub script_name: Ptr<i8>,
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
    pub tracker: Ptr<AllocationTracker>,
}

impl AllocationTrackerScriptData {
    #[inline]
    pub unsafe fn line_ends(&self) -> Ptr<SmallVector<i32, 32>> { self.line_ends.p() }

    pub unsafe fn handle_weak_script_plain(p0: *const WeakCallbackInfo<Self>) { Self::handle_weak_script(Ptr::new(p0)) }
}

impl AllocationTracker {
    #[inline]
    pub unsafe fn trace_tree(&self) -> Ptr<AllocationTraceTree> { self.trace_tree.p() }

    #[inline]
    pub unsafe fn function_info_list(
        &self,
    ) -> Ptr<vector<Ptr<AllocationTrackerFunctionInfo>, allocator<Ptr<AllocationTrackerFunctionInfo>>>> {
        self.function_info_list.p()
    }

    #[inline]
    pub unsafe fn address_to_trace(&self) -> Ptr<AddressToTraceMap> { self.address_to_trace.p() }

    pub const MAX_ALLOCATION_TRACE_LENGTH: i32 = 64;
}

impl AllocationTraceNode {
    pub unsafe fn construct(&self, tree: Ptr<AllocationTraceTree>, function_info_index: u32) {
        self.m().tree = tree;
        self.m().function_info_index = function_info_index;
        self.m().total_size = 0;
        self.m().allocation_count = 0;
        self.m().id = tree.next_node_id();
        self.m().children = vector::<Ptr<Self>, allocator<Ptr<Self>>>::new();
    }

    pub unsafe fn destroy(&self) {
        for node in rt::values(self.children.begin_mut().__i, self.children.end_mut().__i) {
            if !node.is_null() {
                node.destroy();
                rt::operator_delete(node.cast::<rt::c_void>());
            }
        }
        self.children.destroy();
    }

    pub unsafe fn find_child(&self, function_info_index: u32) -> Ptr<Self> {
        for node in rt::values(self.children.begin_mut().__i, self.children.end_mut().__i) {
            if node.function_info_index() == function_info_index {
                return node;
            }
        }
        Ptr::null()
    }

    pub unsafe fn find_or_add_child(&self, function_info_index: u32) -> Ptr<Self> {
        let mut child = self.find_child(function_info_index);
        if child.is_null() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct(self.tree, function_info_index);
            child = p;
            self.children.push_back_copy(child);
        }
        child
    }

    pub unsafe fn add_allocation(&self, size: u32) {
        self.m().total_size = self.total_size.wrapping_add(size);
        self.m().allocation_count = self.allocation_count.wrapping_add(1);
    }

    pub unsafe fn print(&self, mut indent: i32, tracker: Ptr<AllocationTracker>) {
        OS::print(c"%10u %10u %*c".p(), rt::va!(self.total_size, self.allocation_count, indent, b' ' as i32));
        if !tracker.is_null() {
            let info = *tracker.function_info_list().index(self.function_info_index as usize);
            OS::print(c"%s #%u".p(), rt::va!(info.name, self.id));
        } else {
            OS::print(c"%u #%u".p(), rt::va!(self.function_info_index, self.id));
        }
        OS::print(c"\n".p(), rt::va!());
        indent = indent.wrapping_add(2);
        for node in rt::values(self.children.begin_mut().__i, self.children.end_mut().__i) {
            node.print(indent, tracker);
        }
    }
}

impl AllocationTraceTree {
    pub unsafe fn construct(&self) {
        self.m().next_node_id = 1;
        self.root.construct(self.p(), 0);
    }

    pub unsafe fn add_path_from_end(&self, path: Vector<u32>) -> Ptr<AllocationTraceNode> {
        let mut node = self.root();
        let mut entry = path.begin().offset(path.length() as isize).sub(1);
        while entry != path.begin().sub(1) {
            node = node.find_or_add_child(*entry);
            entry = entry.sub(1);
        }
        node
    }

    pub unsafe fn print(&self, tracker: Ptr<AllocationTracker>) {
        OS::print(c"[AllocationTraceTree:]\n".p(), rt::va!());
        OS::print(c"Total size | Allocation count | Function id | id\n".p(), rt::va!());
        self.root().print(0, tracker);
    }
}

impl AllocationTrackerFunctionInfo {
    pub unsafe fn construct(&self) {
        self.m().name = Ptr::new(rt::EMPTY.as_ptr());
        self.m().function_id = 0;
        self.m().script_name = Ptr::new(rt::EMPTY.as_ptr());
        self.m().script_id = 0;
        self.m().start_position = -1;
        self.m().line = -1;
        self.m().column = -1;
    }
}

impl AddressToTraceMap {
    pub unsafe fn add_range(&self, start: usize, size: i32, trace_node_id: u32) {
        let end = start.wrapping_add(size as usize);
        self.remove_range(start, end);
        let new_range = RangeStack::new(start, trace_node_id);
        self.ranges.insert(Ptr::to(&mut pair::with_u1(end, new_range)));
    }

    pub unsafe fn get_trace_node_id(&self, addr: usize) -> u32 {
        let it = MapConstIteratorRangeStack::from___value_type_tree_iterator(
            self.ranges.upper_bound_mut::<TreeNodeRangeStack>(addr.p()),
        );
        if eq_tree_const_iterator(
            it,
            MapConstIteratorRangeStack::from___value_type_tree_iterator(self.ranges.end_mut()),
        ) {
            return 0;
        }
        if it.arrow().second.start <= addr {
            return it.arrow().second.trace_node_id;
        }
        0
    }

    pub unsafe fn move_object(&self, from: usize, to: usize, size: i32) {
        let trace_node_id = self.get_trace_node_id(from);
        if trace_node_id == 0 {
            return;
        }
        self.remove_range(from, from.wrapping_add(size as usize));
        self.add_range(to, size, trace_node_id);
    }

    pub unsafe fn clear(&self) { self.ranges.clear_2(); }

    pub unsafe fn print(&self) {
        printf(c"[AddressToTraceMap (%zu): \n".p(), rt::va!(self.ranges.size()));
        let it = self.ranges.begin_mut();
        while ne(it, self.ranges.end_mut()) {
            printf(
                c"[%p - %p] => %u\n".p(),
                rt::va!(
                    Ptr::new(it.arrow().second.start as *mut rt::c_void),
                    Ptr::new(it.arrow().first as *mut rt::c_void),
                    it.arrow().second.trace_node_id
                ),
            );
            it.inc();
        }
        printf(c"]\n".p(), rt::va!());
    }

    pub unsafe fn remove_range(&self, start: usize, end: usize) {
        let it = self.ranges.upper_bound_mut::<TreeNodeRangeStack>(start.p());
        if eq(it, self.ranges.end_mut()) {
            return;
        }
        let mut prev_range = RangeStack::new(0, 0);
        let to_remove_begin = it;
        if it.arrow().second.start < start {
            prev_range = it.arrow().second;
        }
        loop {
            if it.arrow().first > end {
                if it.arrow().second.start < end {
                    it.arrow().m().second.start = end;
                }
                break;
            }
            it.inc();
            if !ne(it, self.ranges.end_mut()) {
                break;
            }
        }
        self.ranges.erase_with_usize::<allocator<TreeNodeRangeStack>>(
            MapConstIteratorRangeStack::from___value_type_tree_iterator(to_remove_begin),
            MapConstIteratorRangeStack::from___value_type_tree_iterator(it),
        );
        if prev_range.start != 0 {
            self.ranges.insert(Ptr::to(&mut pair::with_u1(start, prev_range)));
        }
    }
}

impl AllocationTracker {
    pub unsafe fn construct(&self, ids: Ptr<HeapObjectsMap>, names: Ptr<StringsStorage>) {
        self.m().ids = ids;
        self.m().names = names;
        self.trace_tree.construct();
        self.m().function_info_list =
            vector::<Ptr<AllocationTrackerFunctionInfo>, allocator<Ptr<AllocationTrackerFunctionInfo>>>::new();
        self.id_to_function_info_index.construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
        self.m().info_index_for_other_state = 0;
        self.address_to_trace.construct();
        self.m().scripts_data_map = UnorderedMapScriptData::new();
        let info = rt::operator_new(size_of::<AllocationTrackerFunctionInfo>()).cast::<AllocationTrackerFunctionInfo>();
        info.construct();
        info.m().name = c"(root)".p();
        self.function_info_list.push_back_copy(info);
    }

    pub unsafe fn destroy(&self) {
        for info in rt::values(self.function_info_list.begin_mut().__i, self.function_info_list.end_mut().__i) {
            if !info.is_null() {
                rt::operator_delete(info.cast::<rt::c_void>());
            }
        }
        self.scripts_data_map.destroy();
        self.address_to_trace.destroy();
        self.id_to_function_info_index.destroy();
        self.function_info_list.destroy();
        self.trace_tree.destroy();
    }

    pub unsafe fn allocation_event(&self, addr: usize, size: i32) {
        let no_gc = DisallowGarbageCollection::new();
        let heap = self.ids.heap();
        // Mark the new block as FreeSpace to make sure the heap is iterable
        // while we are capturing stack trace.
        heap.create_filler_object_at(addr, size, ClearFreedMemoryMode::new(false), optional_2::new());
        let isolate = Isolate::from_heap(heap);
        let mut length: i32 = 0;
        rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
        while !it.done() && length < Self::MAX_ALLOCATION_TRACE_LENGTH {
            let frame = it.frame();
            // During deoptimization, some closures on the stack may not have been
            // materialized yet. Skip them.
            if !is_js_function(frame.unchecked_function()) {
                it.advance();
                continue;
            }
            let shared = frame.function().shared();
            let id = self.ids.find_or_add_entry(
                shared.base.address(),
                shared.size() as u32,
                MarkEntryAccessed::No,
                IsNativeObject::No,
            );
            *self
                .allocation_trace_buffer
                .p()
                .cast::<u32>()
                .offset({
                    let v = length;
                    length += 1;
                    v
                } as isize)
                .m() = self.add_function_info(shared, id, isolate, no_gc.p());
            it.advance();
        }
        if length == 0 {
            let index = self.function_info_index_for_vm_state(isolate.current_vm_state());
            if index != 0 {
                let v = length;
                length += 1;
                *self.allocation_trace_buffer.p().cast::<u32>().offset(v as isize).m() = index;
            }
        }
        let top_node = self.trace_tree.add_path_from_end(
            Vector::<u32>::with_data(self.allocation_trace_buffer.p().cast(), length as usize).to_vector(),
        );
        top_node.add_allocation(size as u32);
        self.address_to_trace.add_range(addr, size, top_node.id());
    }
}

pub unsafe fn snapshot_object_id_hash(id: u32) -> u32 { hash32(id) }

impl AllocationTrackerScriptData {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        &self,
        script: Tagged<script::Script>,
        isolate: Ptr<Isolate>,
        tracker: Ptr<AllocationTracker>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        self.m().script = Global::<Script>::new();
        self.m().script_id = script.id();
        script.get_line_ends(self.line_ends.p(), no_gc);
        self.m().tracker = tracker;
        let script_direct_handle = <DirectHandle<script::Script>>::with_object(script, isolate);
        let local_script = to_api_handle::<Script>(DirectHandle::from_direct_handle_script(script_direct_handle));
        self.script.reset_with_isolate(isolate.cast(), local_script.p());
        self.script.set_weak_with_parameter::<Self>(
            self.p(),
            Some(Self::handle_weak_script_plain),
            WeakCallbackType::Parameter,
        );
    }

    pub unsafe fn destroy(&self) {
        if !self.script.is_empty() {
            self.script.clear_weak();
        }
        self.line_ends.destroy();
        self.script.destroy();
    }

    pub unsafe fn handle_weak_script(data: Ptr<WeakCallbackInfo<Self>>) {
        let script_data = data.get_parameter();
        script_data.script.clear_weak();
        script_data.script.reset();
        script_data.tracker.scripts_data_map.erase_value_2(script_data.script_id.p());
    }
}

impl AllocationTracker {
    pub unsafe fn get_or_create_line_ends(
        &self,
        mut script: Tagged<script::Script>,
        mut isolate: Ptr<Isolate>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> Ptr<SmallVector<i32, 32>> {
        let it = self.scripts_data_map.find_mut_3(Ptr::to(&mut script.id()));
        if unordered_map::eq(it, self.scripts_data_map.end_mut()) {
            let inserted = self.scripts_data_map.try_emplace_move(
                Ptr::to(&mut script.id()),
                script.p(),
                isolate.p(),
                Ptr::to(&mut { self.p() }),
                no_gc,
            );
            check!(inserted.second, c"inserted.second");
            inserted.first.second.line_ends()
        } else {
            it.second.line_ends()
        }
    }

    pub unsafe fn get_script_position_info(
        &self,
        script: Tagged<script::Script>,
        isolate: Ptr<Isolate>,
        start: i32,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> ScriptPositionInfo {
        let mut position_info = ScriptPositionInfo::new();
        if script.has_line_ends() {
            script.get_position_info(start, position_info.p(), OffsetFlag::WithOffset);
        } else {
            script.get_position_info_with_line_ends(
                start,
                position_info.p(),
                self.get_or_create_line_ends(script, isolate, no_gc),
                OffsetFlag::WithOffset,
            );
        }
        position_info
    }

    pub unsafe fn add_function_info(
        &self,
        shared: Tagged<SharedFunctionInfo>,
        id: u32,
        isolate: Ptr<Isolate>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> u32 {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &self.id_to_function_info_index,
            Ptr::to(&mut Ptr::new(id as usize as *mut rt::c_void)),
            snapshot_object_id_hash(id),
        );
        if entry.value.is_null() {
            let info =
                rt::operator_new(size_of::<AllocationTrackerFunctionInfo>()).cast::<AllocationTrackerFunctionInfo>();
            info.construct();
            info.m().name = self.names.get_copy(rt::scoped(shared.debug_name_c_str()).0.get());
            info.m().function_id = id;
            if is_script_heap_object(shared.script()) {
                let script = cast::<script::Script, HeapObject, _, Tagged<script::Script>>(shared.script());
                if is_name(script.name()) {
                    let name = cast::<Name, Object, _, Tagged<Name>>(script.name());
                    info.m().script_name = self.names.get_name(name);
                }
                info.m().script_id = script.id();
                info.m().start_position = shared.start_position();
                let position_info = self.get_script_position_info(script, isolate, info.start_position, no_gc);
                info.m().line = position_info.line;
                info.m().column = position_info.column;
            }
            entry.m().value = Ptr::new(self.function_info_list.size() as *mut rt::c_void);
            self.function_info_list.push_back_copy(info);
        }
        entry.value.raw() as usize as u32
    }

    pub unsafe fn function_info_index_for_vm_state(&self, state: StateTag) -> u32 {
        if !matches!(state, StateTag::OTHER) {
            return 0;
        }
        if self.info_index_for_other_state == 0 {
            let info =
                rt::operator_new(size_of::<AllocationTrackerFunctionInfo>()).cast::<AllocationTrackerFunctionInfo>();
            info.construct();
            info.m().name = c"(V8 API)".p();
            self.m().info_index_for_other_state = self.function_info_list.size() as u32;
            self.function_info_list.push_back_copy(info);
        }
        self.info_index_for_other_state
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/allocation_tracker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
