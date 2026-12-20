// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/allocation-tracker.cc, src/profiler/allocation-tracker.h

use crate::include::v8_persistent_handle::{v8_Global_Script_12db9, v8_PersistentBase_Script_92194};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{OTHER, StateTag};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_ScriptData, weak_callback_type};
use crate::src::api::api::v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6;
use crate::src::base::hashing::hash32;
use crate::src::base::hashmap::{DefaultAllocationPolicy, HashMap, TemplateHashMapImpl_void_ptr_9936};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::SmallVector_i32_32;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::{Vector_const_u32, Vector_u32};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::lib::__optional::optional::optional_AllocationType;
use crate::src::copies::lib::__utility::pair::pair_const_usize_RangeStack;
use crate::src::copies::lib::__vector::vector::{vector_AllocationTraceNode_ptr, vector_FunctionInfo_ptr};
use crate::src::copies::lib::map::{
    __map_const_iterator_4407, __map_iterator_10aa, map_usize_RangeStack, op_eq___map_const_iterator_4407_ref,
    op_eq___map_iterator_10aa_ref, op_ne___map_iterator_10aa_ref,
};
use crate::src::copies::lib::unordered_map::{op_eq___hash_map_iterator_f1dd_ref, unordered_map_i32_ScriptData};
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_Script};
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{Cast_Name_Object_Tagged, Cast_Script_HeapObject_Tagged};
use crate::src::objects::heap_object::{HeapObject, IsJSFunction, IsName, IsScript_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Script, Tagged_SharedFunctionInfo};
use crate::src::profiler::heap_snapshot_generator::{
    HeapObjectsMap, heap_objects_map_is_native_object, heap_objects_map_mark_entry_accessed,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::utils::utils::PrintF;

impl AllocationTraceNode {
    pub unsafe fn ctor(this: *mut Self, tree: *mut AllocationTraceTree, function_info_index: u32) {
        (*this).tree_ = tree;
        (*this).function_info_index_ = function_info_index;
        (*this).total_size_ = 0;
        (*this).allocation_count_ = 0;
        (*this).id_ = AllocationTraceTree::next_node_id(tree);
        (*this).children_ = vector_AllocationTraceNode_ptr::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        for node in rt::values(
            vector_AllocationTraceNode_ptr::begin(&raw mut (*this).children_).__i_,
            vector_AllocationTraceNode_ptr::end(&raw mut (*this).children_).__i_,
        ) {
            if !node.is_null() {
                Self::dtor(node);
                rt::operator_delete(node as *mut rt::c_void);
            }
        }
        vector_AllocationTraceNode_ptr::dtor(&raw mut (*this).children_);
    }

    pub unsafe fn FindChild(this: *mut Self, function_info_index: u32) -> *mut Self {
        for node in rt::values(
            vector_AllocationTraceNode_ptr::begin(&raw mut (*this).children_).__i_,
            vector_AllocationTraceNode_ptr::end(&raw mut (*this).children_).__i_,
        ) {
            if Self::function_info_index(node) == function_info_index {
                return node;
            }
        }
        std::ptr::null_mut::<Self>()
    }

    pub unsafe fn FindOrAddChild(this: *mut Self, function_info_index: u32) -> *mut Self {
        let mut child = Self::FindChild(this, function_info_index);
        if child.is_null() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1, (*this).tree_, function_info_index);
            child = p_1;
            vector_AllocationTraceNode_ptr::push_back(&raw mut (*this).children_, &raw const child);
        }
        child
    }

    pub unsafe fn AddAllocation(this: *mut Self, size: u32) {
        (*this).total_size_ = (*this).total_size_.wrapping_add(size);
        (*this).allocation_count_ = (*this).allocation_count_.wrapping_add(1);
    }

    pub unsafe fn Print(this: *mut Self, mut indent: i32, tracker: *mut AllocationTracker) {
        OS::Print(
            c"%10u %10u %*c".as_ptr(),
            rt::va!((*this).total_size_, (*this).allocation_count_, indent, b' ' as i32),
        );
        if !tracker.is_null() {
            let info = *vector_FunctionInfo_ptr::op_index(
                AllocationTracker::function_info_list(tracker),
                (*this).function_info_index_ as usize,
            );
            OS::Print(c"%s #%u".as_ptr(), rt::va!((*info).name, (*this).id_));
        } else {
            OS::Print(c"%u #%u".as_ptr(), rt::va!((*this).function_info_index_, (*this).id_));
        }
        OS::Print(c"\n".as_ptr(), rt::va!());
        indent = indent.wrapping_add(2);
        for node in rt::values(
            vector_AllocationTraceNode_ptr::begin(&raw mut (*this).children_).__i_,
            vector_AllocationTraceNode_ptr::end(&raw mut (*this).children_).__i_,
        ) {
            Self::Print(node, indent, tracker);
        }
    }
}

impl AllocationTraceTree {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).next_node_id_ = 1;
        AllocationTraceNode::ctor(&raw mut (*this).root_, this, 0);
    }

    pub unsafe fn AddPathFromEnd(this: *mut Self, path: Vector_const_u32) -> *mut AllocationTraceNode {
        let mut node = Self::root(this);
        let mut entry: *const u32 = path.begin().offset(path.length() as isize).sub(1);
        while entry != path.begin().sub(1) {
            node = AllocationTraceNode::FindOrAddChild(node, *entry);
            entry = entry.sub(1);
        }
        node
    }

    pub unsafe fn Print(this: *mut Self, tracker: *mut AllocationTracker) {
        OS::Print(c"[AllocationTraceTree:]\n".as_ptr(), rt::va!());
        OS::Print(c"Total size | Allocation count | Function id | id\n".as_ptr(), rt::va!());
        AllocationTraceNode::Print(Self::root(this), 0, tracker);
    }
}

impl AllocationTracker_FunctionInfo {
    pub unsafe fn ctor(this: *mut Self) {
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
    pub unsafe fn AddRange(this: *mut Self, start: usize, size: i32, trace_node_id: u32) {
        let end: usize = start.wrapping_add(size as usize);
        Self::RemoveRange(this, start, end);
        let new_range = AddressToTraceMap_RangeStack::new(start, trace_node_id);
        map_usize_RangeStack::insert(
            &raw mut (*this).ranges_,
            &mut pair_const_usize_RangeStack::new_usize_ref_RangeStack_ref_0(end, new_range),
        );
    }

    pub unsafe fn GetTraceNodeId(this: *mut Self, addr: usize) -> u32 {
        let it = __map_const_iterator_4407::new(map_usize_RangeStack::upper_bound(
            &raw mut (*this).ranges_,
            &raw const addr,
        ));
        if op_eq___map_const_iterator_4407_ref(
            it,
            __map_const_iterator_4407::new(map_usize_RangeStack::end(&raw mut (*this).ranges_)),
        ) {
            return 0;
        }
        if (*__map_const_iterator_4407::op_arrow(&raw const it)).second.start <= addr {
            return (*__map_const_iterator_4407::op_arrow(&raw const it)).second.trace_node_id;
        }
        0
    }

    pub unsafe fn MoveObject(this: *mut Self, from: usize, to: usize, size: i32) {
        let trace_node_id = Self::GetTraceNodeId(this, from);
        if trace_node_id == 0 {
            return;
        }
        Self::RemoveRange(this, from, from.wrapping_add(size as usize));
        Self::AddRange(this, to, size, trace_node_id);
    }

    pub unsafe fn Clear(this: *mut Self) { map_usize_RangeStack::clear(&raw mut (*this).ranges_); }

    pub unsafe fn Print(this: *mut Self) {
        PrintF(
            c"[AddressToTraceMap (%zu): \n".as_ptr(),
            rt::va!(map_usize_RangeStack::size(&raw const (*this).ranges_)),
        );
        let mut it = map_usize_RangeStack::begin(&raw mut (*this).ranges_);
        while op_ne___map_iterator_10aa_ref(it, map_usize_RangeStack::end(&raw mut (*this).ranges_)) {
            PrintF(
                c"[%p - %p] => %u\n".as_ptr(),
                rt::va!(
                    (*__map_iterator_10aa::op_arrow(&raw const it)).second.start as *mut rt::c_void,
                    (*__map_iterator_10aa::op_arrow(&raw const it)).first as *mut rt::c_void,
                    (*__map_iterator_10aa::op_arrow(&raw const it)).second.trace_node_id
                ),
            );
            __map_iterator_10aa::op_inc(&raw mut it);
        }
        PrintF(c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn RemoveRange(this: *mut Self, start: usize, end: usize) {
        let mut it = map_usize_RangeStack::upper_bound(&raw mut (*this).ranges_, &raw const start);
        if op_eq___map_iterator_10aa_ref(it, map_usize_RangeStack::end(&raw mut (*this).ranges_)) {
            return;
        }
        let mut prev_range = AddressToTraceMap_RangeStack::new(0, 0);
        let to_remove_begin = it;
        if (*__map_iterator_10aa::op_arrow(&raw const it)).second.start < start {
            prev_range = (*__map_iterator_10aa::op_arrow(&raw const it)).second;
        }
        loop {
            if (*__map_iterator_10aa::op_arrow(&raw const it)).first > end {
                if (*__map_iterator_10aa::op_arrow(&raw const it)).second.start < end {
                    (*__map_iterator_10aa::op_arrow(&raw const it)).second.start = end;
                }
                break;
            }
            __map_iterator_10aa::op_inc(&raw mut it);
            if !op_ne___map_iterator_10aa_ref(it, map_usize_RangeStack::end(&raw mut (*this).ranges_)) {
                break;
            }
        }
        map_usize_RangeStack::erase(
            &raw mut (*this).ranges_,
            __map_const_iterator_4407::new(to_remove_begin),
            __map_const_iterator_4407::new(it),
        );
        if prev_range.start != 0 {
            map_usize_RangeStack::insert(
                &raw mut (*this).ranges_,
                &mut pair_const_usize_RangeStack::new_usize_ref_RangeStack_ref_0(start, prev_range),
            );
        }
    }
}

impl AllocationTracker {
    pub unsafe fn ctor(this: *mut Self, ids: *mut HeapObjectsMap, names: *mut StringsStorage) {
        (*this).ids_ = ids;
        (*this).names_ = names;
        AllocationTraceTree::ctor(&raw mut (*this).trace_tree_);
        (*this).function_info_list_ = vector_FunctionInfo_ptr::new();
        HashMap::ctor(
            &raw mut (*this).id_to_function_info_index_,
            TemplateHashMapImpl_void_ptr_9936::kDefaultHashMapCapacity,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).info_index_for_other_state_ = 0;
        AddressToTraceMap::ctor(&raw mut (*this).address_to_trace_);
        (*this).scripts_data_map_ = unordered_map_i32_ScriptData::new();
        let info: *mut AllocationTracker_FunctionInfo =
            rt::operator_new(size_of::<AllocationTracker_FunctionInfo>()) as *mut AllocationTracker_FunctionInfo;
        AllocationTracker_FunctionInfo::ctor(info);
        (*info).name = c"(root)".as_ptr();
        vector_FunctionInfo_ptr::push_back(&raw mut (*this).function_info_list_, &raw const info);
    }

    pub unsafe fn dtor(this: *mut Self) {
        for info in rt::values(
            vector_FunctionInfo_ptr::begin(&raw mut (*this).function_info_list_).__i_,
            vector_FunctionInfo_ptr::end(&raw mut (*this).function_info_list_).__i_,
        ) {
            if !info.is_null() {
                rt::operator_delete(info as *mut rt::c_void);
            }
        }
        unordered_map_i32_ScriptData::dtor(&raw mut (*this).scripts_data_map_);
        AddressToTraceMap::dtor(&raw mut (*this).address_to_trace_);
        HashMap::dtor(&raw mut (*this).id_to_function_info_index_);
        vector_FunctionInfo_ptr::dtor(&raw mut (*this).function_info_list_);
        AllocationTraceTree::dtor(&raw mut (*this).trace_tree_);
    }

    pub unsafe fn AllocationEvent(this: *mut Self, addr: usize, size: i32) {
        let no_gc = DisallowGarbageCollection::new();
        let heap = HeapObjectsMap::heap((*this).ids_);
        // Mark the new block as FreeSpace to make sure the heap is iterable
        // while we are capturing stack trace.
        Heap::CreateFillerObjectAt(heap, addr, size, ClearFreedMemoryMode::new(false), optional_AllocationType::new());
        let isolate = Isolate::FromHeap(heap);
        let mut length: i32 = 0;
        let mut it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
        while !JavaScriptStackFrameIterator::done(&raw const it) && length < Self::kMaxAllocationTraceLength {
            let frame = JavaScriptStackFrameIterator::frame(&raw const it);
            // During deoptimization, some closures on the stack may not have been
            // materialized yet. Skip them.
            if !IsJSFunction(JavaScriptFrame::unchecked_function(frame)) {
                JavaScriptStackFrameIterator::Advance(&raw mut it);
                continue;
            }
            let shared = JSFunction::shared(JavaScriptFrame::function(frame).op_arrow());
            let id = HeapObjectsMap::FindOrAddEntry(
                (*this).ids_,
                shared.base.address(),
                HeapObject::Size(shared.op_arrow() as *const HeapObject) as u32,
                heap_objects_map_mark_entry_accessed::kNo,
                heap_objects_map_is_native_object::kNo,
            );
            *(&raw mut (*this).allocation_trace_buffer_ as *mut u32).offset({
                let v_1 = length;
                length = v_1.wrapping_add(1);
                v_1
            } as isize) = Self::AddFunctionInfo(this, shared, id, isolate, &raw const no_gc);
            JavaScriptStackFrameIterator::Advance(&raw mut it);
        }
        if length == 0 {
            let index = Self::functionInfoIndexForVMState(this, Isolate::current_vm_state(isolate));
            if index != 0 {
                let v_2 = length;
                length = v_2.wrapping_add(1);
                *(&raw mut (*this).allocation_trace_buffer_ as *mut u32).offset(v_2 as isize) = index;
            }
        }
        let top_node = AllocationTraceTree::AddPathFromEnd(
            &raw mut (*this).trace_tree_,
            Vector_u32::new(&raw mut (*this).allocation_trace_buffer_ as *mut u32, length as usize)
                .to_Vector_const_u32_u32(),
        );
        AllocationTraceNode::AddAllocation(top_node, size as u32);
        AddressToTraceMap::AddRange(&raw mut (*this).address_to_trace_, addr, size, AllocationTraceNode::id(top_node));
    }
}

pub unsafe fn SnapshotObjectIdHash(id: u32) -> u32 { hash32(id) }

impl AllocationTracker_ScriptData {
    pub unsafe fn ctor(
        this: *mut Self,
        script: Tagged_Script,
        isolate: *mut Isolate,
        tracker: *mut AllocationTracker,
        no_gc: *const DisallowGarbageCollection,
    ) {
        (*this).script_ = v8_Global_Script_12db9::new();
        (*this).script_id_ = Script::id(script.op_arrow());
        Script::GetLineEnds(&raw mut (*this).line_ends_, script.op_arrow(), no_gc);
        (*this).tracker_ = tracker;
        let script_direct_handle = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(script, isolate);
        let local_script = v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6(
            DirectHandle_Object::new_Script_DirectHandle_Script(script_direct_handle),
        );
        v8_PersistentBase_Script_92194::Reset_Script(
            &raw mut (*this).script_.base,
            isolate as *mut crate::include::v8_isolate::Isolate,
            &raw const local_script,
        );
        v8_PersistentBase_Script_92194::SetWeak_ScriptData(
            &raw mut (*this).script_.base,
            this,
            Some(Self::HandleWeakScript),
            weak_callback_type::kParameter,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).script_.base.base.IsEmpty() {
            v8_PersistentBase_Script_92194::ClearWeak_void(&raw mut (*this).script_.base);
        }
        SmallVector_i32_32::dtor(&raw mut (*this).line_ends_);
        v8_Global_Script_12db9::dtor(&raw mut (*this).script_);
    }

    pub unsafe fn HandleWeakScript(data: *const WeakCallbackInfo_ScriptData) {
        let script_data = WeakCallbackInfo_ScriptData::GetParameter(data);
        v8_PersistentBase_Script_92194::ClearWeak_void(&raw mut (*script_data).script_.base);
        v8_PersistentBase_Script_92194::Reset(&raw mut (*script_data).script_.base);
        unordered_map_i32_ScriptData::erase(
            &raw mut (*(*script_data).tracker_).scripts_data_map_,
            &raw const (*script_data).script_id_,
        );
    }
}

impl AllocationTracker {
    pub unsafe fn GetOrCreateLineEnds(
        this: *mut Self,
        mut script: Tagged_Script,
        mut isolate: *mut Isolate,
        no_gc: *const DisallowGarbageCollection,
    ) -> *mut SmallVector_i32_32 {
        let it = unordered_map_i32_ScriptData::find(&raw mut (*this).scripts_data_map_, &Script::id(script.op_arrow()));
        if op_eq___hash_map_iterator_f1dd_ref(it, unordered_map_i32_ScriptData::end(&raw mut (*this).scripts_data_map_))
        {
            let inserted = unordered_map_i32_ScriptData::try_emplace_ca54(
                &raw mut (*this).scripts_data_map_,
                &mut Script::id(script.op_arrow()),
                &raw mut script,
                &raw mut isolate,
                &mut { this },
                no_gc,
            );
            rt::check!(inserted.second, V8_Fatal, c"inserted.second");
            AllocationTracker_ScriptData::line_ends(&raw mut (*inserted.first.op_arrow()).second)
        } else {
            AllocationTracker_ScriptData::line_ends(&raw mut (*it.op_arrow()).second)
        }
    }

    pub unsafe fn GetScriptPositionInfo(
        this: *mut Self,
        script: Tagged_Script,
        isolate: *mut Isolate,
        start: i32,
        no_gc: *const DisallowGarbageCollection,
    ) -> Script_PositionInfo {
        let mut position_info = Script_PositionInfo::new();
        if Script::has_line_ends(script.op_arrow()) {
            Script::GetPositionInfo(script.op_arrow(), start, &raw mut position_info, script_offset_flag::kWithOffset);
        } else {
            Script::GetPositionInfoWithLineEnds(
                script.op_arrow(),
                start,
                &raw mut position_info,
                Self::GetOrCreateLineEnds(this, script, isolate, no_gc),
                script_offset_flag::kWithOffset,
            );
        }
        position_info
    }

    pub unsafe fn AddFunctionInfo(
        this: *mut Self,
        shared: Tagged_SharedFunctionInfo,
        id: u32,
        isolate: *mut Isolate,
        no_gc: *const DisallowGarbageCollection,
    ) -> u32 {
        let entry = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
            &raw mut (*this).id_to_function_info_index_.base,
            &(id as usize as *mut rt::c_void),
            SnapshotObjectIdHash(id),
        );
        if (*entry).value.is_null() {
            let info: *mut AllocationTracker_FunctionInfo =
                rt::operator_new(size_of::<AllocationTracker_FunctionInfo>()) as *mut AllocationTracker_FunctionInfo;
            AllocationTracker_FunctionInfo::ctor(info);
            (*info).name = StringsStorage::GetCopy(
                (*this).names_,
                rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow())).0.get(),
            );
            (*info).function_id = id;
            if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow())) {
                let script = Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                if IsName(Script::name(script.op_arrow())) {
                    let name =
                        Cast_Name_Object_Tagged(Script::name(script.op_arrow()), SourceLocation::CurrentIfDebug());
                    (*info).script_name = StringsStorage::GetName_Tagged_Name((*this).names_, name);
                }
                (*info).script_id = Script::id(script.op_arrow());
                (*info).start_position = SharedFunctionInfo::StartPosition(shared.op_arrow());
                let position_info = Self::GetScriptPositionInfo(this, script, isolate, (*info).start_position, no_gc);
                (*info).line = position_info.line;
                (*info).column = position_info.column;
            }
            (*entry).value = vector_FunctionInfo_ptr::size(&raw const (*this).function_info_list_) as *mut rt::c_void;
            vector_FunctionInfo_ptr::push_back(&raw mut (*this).function_info_list_, &raw const info);
        }
        (*entry).value as usize as u32
    }

    pub unsafe fn functionInfoIndexForVMState(this: *mut Self, state: StateTag) -> u32 {
        if state != OTHER {
            return 0;
        }
        if (*this).info_index_for_other_state_ == 0 {
            let info: *mut AllocationTracker_FunctionInfo =
                rt::operator_new(size_of::<AllocationTracker_FunctionInfo>()) as *mut AllocationTracker_FunctionInfo;
            AllocationTracker_FunctionInfo::ctor(info);
            (*info).name = c"(V8 API)".as_ptr();
            (*this).info_index_for_other_state_ =
                vector_FunctionInfo_ptr::size(&raw const (*this).function_info_list_) as u32;
            vector_FunctionInfo_ptr::push_back(&raw mut (*this).function_info_list_, &raw const info);
        }
        (*this).info_index_for_other_state_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTraceNode {
    pub tree_: *mut AllocationTraceTree,
    pub function_info_index_: u32,
    pub total_size_: u32,
    pub allocation_count_: u32,
    pub id_: u32,
    pub children_: vector_AllocationTraceNode_ptr,
}

impl AllocationTraceNode {
    #[inline]
    pub unsafe fn function_info_index(this: *const Self) -> u32 { (*this).function_info_index_ }

    #[inline]
    pub unsafe fn allocation_size(this: *const Self) -> u32 { (*this).total_size_ }

    #[inline]
    pub unsafe fn allocation_count(this: *const Self) -> u32 { (*this).allocation_count_ }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const vector_AllocationTraceNode_ptr { &raw const (*this).children_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTraceTree {
    pub next_node_id_: u32,
    pub root_: AllocationTraceNode,
}

impl AllocationTraceTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationTraceNode::dtor(&raw mut (*this).root_); }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut AllocationTraceNode { &raw mut (*this).root_ }

    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        let v_1 = (*this).next_node_id_;
        (*this).next_node_id_ = v_1.wrapping_add(1);
        v_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToTraceMap {
    pub ranges_: map_usize_RangeStack,
}

impl rt::Destroy for AddressToTraceMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddressToTraceMap) { AddressToTraceMap::dtor(this) }
}

impl AddressToTraceMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { map_usize_RangeStack::ctor(&raw mut (*this).ranges_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_usize_RangeStack::dtor(&raw mut (*this).ranges_); }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { map_usize_RangeStack::size(&raw const (*this).ranges_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressToTraceMap_RangeStack {
    pub start: usize,
    pub trace_node_id: u32,
}

impl AddressToTraceMap_RangeStack {
    #[inline]
    pub unsafe fn new(start: usize, node_id: u32) -> Self { Self { start, trace_node_id: node_id } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTracker {
    pub ids_: *mut HeapObjectsMap,
    pub names_: *mut StringsStorage,
    pub trace_tree_: AllocationTraceTree,
    pub allocation_trace_buffer_: [u32; 64],
    pub function_info_list_: vector_FunctionInfo_ptr,
    pub id_to_function_info_index_: HashMap,
    pub info_index_for_other_state_: u32,
    pub address_to_trace_: AddressToTraceMap,
    pub scripts_data_map_: unordered_map_i32_ScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTracker_FunctionInfo {
    pub name: *const i8,
    pub function_id: u32,
    pub script_name: *const i8,
    pub script_id: i32,
    pub start_position: i32,
    pub line: i32,
    pub column: i32,
}

impl AllocationTracker {
    #[inline]
    pub unsafe fn trace_tree(this: *mut Self) -> *mut AllocationTraceTree { &raw mut (*this).trace_tree_ }

    #[inline]
    pub unsafe fn function_info_list(this: *const Self) -> *const vector_FunctionInfo_ptr {
        &raw const (*this).function_info_list_
    }

    #[inline]
    pub unsafe fn address_to_trace(this: *mut Self) -> *mut AddressToTraceMap { &raw mut (*this).address_to_trace_ }

    pub const kMaxAllocationTraceLength: i32 = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTracker_ScriptData {
    pub script_: v8_Global_Script_12db9,
    pub script_id_: i32,
    pub line_ends_: SmallVector_i32_32,
    pub tracker_: *mut AllocationTracker,
}

impl AllocationTracker_ScriptData {
    #[inline]
    pub unsafe fn line_ends(this: *mut Self) -> *mut SmallVector_i32_32 { &raw mut (*this).line_ends_ }
}
