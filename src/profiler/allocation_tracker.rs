// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/allocation-tracker.cc, src/profiler/allocation-tracker.h

use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{OTHER, StateTag};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__tree_const_iterator_1824, __tree_iterator_401f, __tree_node_66eb};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_AllocationTraceNode_ptr, vector_FunctionInfo_ptr};
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    map_usize_RangeStack,
};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_i32_ScriptData};
use crate::opaque::ClearFreedMemoryModeTag;
use crate::src::api::api::ToApiHandle;
use crate::src::base::hashing::hash32;
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, PointerTemplateHashMapImpl, TemplateHashMapImpl_void_ptr_9936,
    TemplateHashMapImpl_void_ptr_9936_Impl, kDefaultHashMapCapacity,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::SmallVector_i32_32;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{HeapObject, IsJSFunction, IsName, IsScript_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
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
        vector_AllocationTraceNode_ptr::__Cr_dtor_6810b(&raw mut (*this).children_);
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
            vector_AllocationTraceNode_ptr::__Cr_push_back_T_7444b(&raw mut (*this).children_, child);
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
            let info = *vector_FunctionInfo_ptr::op_index_const(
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

    pub unsafe fn AddPathFromEnd(this: *mut Self, path: base_Vector_d161b<u32>) -> *mut AllocationTraceNode {
        let mut node = Self::root(this);
        let mut entry = path.begin().offset(path.length() as isize).sub(1);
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
        let end = start.wrapping_add(size as usize);
        Self::RemoveRange(this, start, end);
        let new_range = AddressToTraceMap_RangeStack::new(start, trace_node_id);
        map_usize_RangeStack::insert_pair_const_usize_RangeStack_ref(
            &raw mut (*this).ranges_,
            &mut pair::<usize, AddressToTraceMap_RangeStack>::__Cr_new_T_T_155_a811d(end, new_range),
        );
    }

    pub unsafe fn GetTraceNodeId(this: *mut Self, addr: usize) -> u32 {
        let it = __map_const_iterator::<__tree_const_iterator_1824>::__Cr_new_T_d1179(
            map_usize_RangeStack::__Cr_upper_bound_usize_ref_b5175(&raw mut (*this).ranges_, &raw const addr),
        );
        if __Cr_op_eq_T_T_70eaf::<usize, AddressToTraceMap_RangeStack, __tree_node_66eb>(
            it,
            __map_const_iterator::<__tree_const_iterator_1824>::__Cr_new_T_d1179(map_usize_RangeStack::end::<
                __tree_node_66eb,
            >(
                &raw mut (*this).ranges_
            )),
        ) {
            return 0;
        }
        if (*__map_const_iterator::<__tree_const_iterator_1824>::__Cr_op_arrow_const_d574b(&raw const it)).second.start
            <= addr
        {
            return (*__map_const_iterator::<__tree_const_iterator_1824>::__Cr_op_arrow_const_d574b(&raw const it))
                .second
                .trace_node_id;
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

    pub unsafe fn Clear(this: *mut Self) { map_usize_RangeStack::__Cr_clear_c66c5(&raw mut (*this).ranges_); }

    pub unsafe fn Print(this: *mut Self) {
        PrintF(
            c"[AddressToTraceMap (%zu): \n".as_ptr(),
            rt::va!(map_usize_RangeStack::size(&raw const (*this).ranges_)),
        );
        let mut it = map_usize_RangeStack::begin::<__tree_node_66eb>(&raw mut (*this).ranges_);
        while __Cr_op_ne_T_T_c0603::<usize, AddressToTraceMap_RangeStack, __tree_node_66eb>(
            it,
            map_usize_RangeStack::end::<__tree_node_66eb>(&raw mut (*this).ranges_),
        ) {
            PrintF(
                c"[%p - %p] => %u\n".as_ptr(),
                rt::va!(
                    (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).second.start
                        as *mut rt::c_void,
                    (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).first
                        as *mut rt::c_void,
                    (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .trace_node_id
                ),
            );
            __map_iterator::<__tree_iterator_401f>::op_inc(&raw mut it);
        }
        PrintF(c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn RemoveRange(this: *mut Self, start: usize, end: usize) {
        let mut it = map_usize_RangeStack::__Cr_upper_bound_usize_ref_b5175(&raw mut (*this).ranges_, &raw const start);
        if __Cr_op_eq_T_T_414b9::<usize, AddressToTraceMap_RangeStack, __tree_node_66eb>(
            it,
            map_usize_RangeStack::end::<__tree_node_66eb>(&raw mut (*this).ranges_),
        ) {
            return;
        }
        let mut prev_range = AddressToTraceMap_RangeStack::new(0, 0);
        let to_remove_begin = it;
        if (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).second.start < start {
            prev_range = (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        }
        loop {
            if (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).first > end {
                if (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).second.start
                    < end
                {
                    (*__map_iterator::<__tree_iterator_401f>::__Cr_op_arrow_const_f7497(&raw const it)).second.start =
                        end;
                }
                break;
            }
            __map_iterator::<__tree_iterator_401f>::op_inc(&raw mut it);
            if !__Cr_op_ne_T_T_c0603::<usize, AddressToTraceMap_RangeStack, __tree_node_66eb>(
                it,
                map_usize_RangeStack::end::<__tree_node_66eb>(&raw mut (*this).ranges_),
            ) {
                break;
            }
        }
        map_usize_RangeStack::erase___map_const_iterator_4407(
            &raw mut (*this).ranges_,
            __map_const_iterator::<__tree_const_iterator_1824>::__Cr_new_T_d1179(to_remove_begin),
            __map_const_iterator::<__tree_const_iterator_1824>::__Cr_new_T_d1179(it),
        );
        if prev_range.start != 0 {
            map_usize_RangeStack::insert_pair_const_usize_RangeStack_ref(
                &raw mut (*this).ranges_,
                &mut pair::<usize, AddressToTraceMap_RangeStack>::__Cr_new_T_T_155_a811d(start, prev_range),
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
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::ctor_DefaultAllocationPolicy(&raw mut (*this).id_to_function_info_index_, kDefaultHashMapCapacity, rt::zeroed!(DefaultAllocationPolicy));
        (*this).info_index_for_other_state_ = 0;
        AddressToTraceMap::ctor(&raw mut (*this).address_to_trace_);
        (*this).scripts_data_map_ = unordered_map_i32_ScriptData::new();
        let info = rt::operator_new(size_of::<AllocationTracker_FunctionInfo>()) as *mut AllocationTracker_FunctionInfo;
        AllocationTracker_FunctionInfo::ctor(info);
        (*info).name = c"(root)".as_ptr();
        vector_FunctionInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).function_info_list_, info);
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
        unordered_map_i32_ScriptData::__Cr_dtor_d5e3f(&raw mut (*this).scripts_data_map_);
        AddressToTraceMap::dtor(&raw mut (*this).address_to_trace_);
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::dtor(
            &raw mut (*this).id_to_function_info_index_,
        );
        vector_FunctionInfo_ptr::__Cr_dtor_6810b(&raw mut (*this).function_info_list_);
        AllocationTraceTree::dtor(&raw mut (*this).trace_tree_);
    }

    pub unsafe fn AllocationEvent(this: *mut Self, addr: usize, size: i32) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let heap = HeapObjectsMap::heap((*this).ids_);
        // Mark the new block as FreeSpace to make sure the heap is iterable
        // while we are capturing stack trace.
        Heap::CreateFillerObjectAt(
            heap,
            addr,
            size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        let isolate = Isolate::FromHeap(heap);
        let mut length: i32 = 0;
        rt::local!(it, JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(it, isolate);
        while !JavaScriptStackFrameIterator::done(it) && length < Self::kMaxAllocationTraceLength {
            let frame = JavaScriptStackFrameIterator::frame(it);
            // During deoptimization, some closures on the stack may not have been
            // materialized yet. Skip them.
            if !IsJSFunction(JavaScriptFrame::unchecked_function(frame)) {
                JavaScriptStackFrameIterator::Advance(it);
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
            JavaScriptStackFrameIterator::Advance(it);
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
            base_Vector_02473::<u32>::new_T_usize(
                &raw mut (*this).allocation_trace_buffer_ as *mut u32,
                length as usize,
            )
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
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        isolate: *mut Isolate,
        tracker: *mut AllocationTracker,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        (*this).script_ = Global::<crate::src::debug::debug_interface::Script>::new();
        (*this).script_id_ = Script::id(script.op_arrow());
        Script::GetLineEnds(&raw mut (*this).line_ends_, script.op_arrow(), no_gc);
        (*this).tracker_ = tracker;
        let script_direct_handle = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(script, isolate);
        let local_script = ToApiHandle::<crate::src::debug::debug_interface::Script>(
            DirectHandle::<Object>::new_T_669::<Script>(script_direct_handle),
        );
        PersistentBase::<crate::src::debug::debug_interface::Script>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).script_.base,
            isolate as *mut crate::include::v8_isolate::Isolate,
            &raw const local_script,
        );
        PersistentBase::<crate::src::debug::debug_interface::Script>::SetWeak_T::<Self>(
            &raw mut (*this).script_.base,
            this,
            Some(Self::HandleWeakScript),
            weak_callback_type::kParameter,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).script_.base.base.IsEmpty() {
            PersistentBase::<crate::src::debug::debug_interface::Script>::ClearWeak(&raw mut (*this).script_.base);
        }
        SmallVector_i32_32::base_dtor_3888b(&raw mut (*this).line_ends_);
        Global::<crate::src::debug::debug_interface::Script>::dtor(&raw mut (*this).script_);
    }

    pub unsafe fn HandleWeakScript(data: *const WeakCallbackInfo<Self, Self>) {
        let script_data = WeakCallbackInfo::<Self, Self>::GetParameter(data);
        PersistentBase::<crate::src::debug::debug_interface::Script>::ClearWeak(&raw mut (*script_data).script_.base);
        PersistentBase::<crate::src::debug::debug_interface::Script>::Reset(&raw mut (*script_data).script_.base);
        unordered_map_i32_ScriptData::__Cr_erase_i32_ref_04f3d(
            &raw mut (*(*script_data).tracker_).scripts_data_map_,
            &raw const (*script_data).script_id_,
        );
    }
}

impl AllocationTracker {
    pub unsafe fn GetOrCreateLineEnds(
        this: *mut Self,
        mut script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        mut isolate: *mut Isolate,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> *mut SmallVector_i32_32 {
        let it = unordered_map_i32_ScriptData::__Cr_find_i32_ref_9cb8f(
            &raw mut (*this).scripts_data_map_,
            &Script::id(script.op_arrow()),
        );
        if __Cr_op_eq_T_T_95895::<i32, AllocationTracker_ScriptData>(
            it,
            unordered_map_i32_ScriptData::end(&raw mut (*this).scripts_data_map_),
        ) {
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
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        isolate: *mut Isolate,
        start: i32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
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
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        id: u32,
        isolate: *mut Isolate,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> u32 {
        let entry = TemplateHashMapImpl_void_ptr_9936::base_LookupOrInsert_void_ptr_ref_u32_3edc1(
            &raw mut (*this).id_to_function_info_index_.base,
            &(id as usize as *mut rt::c_void),
            SnapshotObjectIdHash(id),
        );
        if (*entry).value.is_null() {
            let info =
                rt::operator_new(size_of::<AllocationTracker_FunctionInfo>()) as *mut AllocationTracker_FunctionInfo;
            AllocationTracker_FunctionInfo::ctor(info);
            (*info).name = StringsStorage::GetCopy(
                (*this).names_,
                rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow())).0.get(),
            );
            (*info).function_id = id;
            if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow())) {
                let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                if IsName(Script::name(script.op_arrow())) {
                    let name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                        Script::name(script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    (*info).script_name = StringsStorage::GetName_Tagged_Name((*this).names_, name);
                }
                (*info).script_id = Script::id(script.op_arrow());
                (*info).start_position = SharedFunctionInfo::StartPosition(shared.op_arrow());
                let position_info = Self::GetScriptPositionInfo(this, script, isolate, (*info).start_position, no_gc);
                (*info).line = position_info.line;
                (*info).column = position_info.column;
            }
            (*entry).value = vector_FunctionInfo_ptr::size(&raw const (*this).function_info_list_) as *mut rt::c_void;
            vector_FunctionInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).function_info_list_, info);
        }
        (*entry).value as usize as u32
    }

    pub unsafe fn functionInfoIndexForVMState(this: *mut Self, state: StateTag) -> u32 {
        if state != OTHER {
            return 0;
        }
        if (*this).info_index_for_other_state_ == 0 {
            let info =
                rt::operator_new(size_of::<AllocationTracker_FunctionInfo>()) as *mut AllocationTracker_FunctionInfo;
            AllocationTracker_FunctionInfo::ctor(info);
            (*info).name = c"(V8 API)".as_ptr();
            (*this).info_index_for_other_state_ =
                vector_FunctionInfo_ptr::size(&raw const (*this).function_info_list_) as u32;
            vector_FunctionInfo_ptr::__Cr_push_back_T_7444b(&raw mut (*this).function_info_list_, info);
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
    pub unsafe fn dtor(this: *mut Self) { map_usize_RangeStack::__Cr_dtor_d75ed(&raw mut (*this).ranges_); }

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
    pub allocation_trace_buffer_: [u32; AllocationTracker::kMaxAllocationTraceLength as usize],
    pub function_info_list_: vector_FunctionInfo_ptr,
    pub id_to_function_info_index_:
        PointerTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>,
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
    pub script_: Global<crate::src::debug::debug_interface::Script>,
    pub script_id_: i32,
    pub line_ends_: SmallVector_i32_32,
    pub tracker_: *mut AllocationTracker,
}

impl AllocationTracker_ScriptData {
    #[inline]
    pub unsafe fn line_ends(this: *mut Self) -> *mut SmallVector_i32_32 { &raw mut (*this).line_ends_ }
}
