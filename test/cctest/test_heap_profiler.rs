// Copyright 2011 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// Tests for heap profiler
//
// From test/cctest/test-heap-profiler.cc

use crate::imports::{stderr, strcmp};
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, backing_store_initialization_mode};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::{Isolate, Isolate_DisallowJavascriptExecutionScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{
    HandleScope, Local_Array, Local_ArrayBuffer, Local_Context, Local_Data, Local_FixedArray, Local_Function,
    Local_FunctionTemplate, Local_Integer, Local_Map, Local_Module, Local_Name, Local_Number, Local_Object,
    Local_ObjectTemplate, Local_Signature, Local_String_, Local_Symbol, Local_Value, MaybeLocal_Module,
    MaybeLocal_Number, MaybeLocal_Object, MaybeLocal_ObjectTemplate, MaybeLocal_Promise, MaybeLocal_String_,
    MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, Private, side_effect_type};
use crate::include::v8_persistent_handle::{
    Global_Module, Global_Object, PersistentBase_Module, PersistentBase_Object, PersistentBase_String_,
    PersistentBase_Value, PersistentHandleVisitor, Persistent_Value,
};
use crate::include::v8_primitive::{
    Integer, Number, String_, String__ExternalOneByteStringResource, String__ExternalStringResource,
    String__ExternalStringResourceBase, String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    String__Utf8Value, Symbol, new_string_type,
};
use crate::include::v8_profiler::{
    ActivityControl, ActivityControl_ControlOption, AllocationProfile, AllocationProfile_Node, EmbedderGraph,
    EmbedderGraph_Node, EmbedderGraph_Node_Detachedness, EmbedderGraph_Node_vtable, HeapGraphEdge_Type, HeapGraphNode,
    HeapGraphNode_Type, HeapProfiler, HeapProfiler_ContextNameResolver, HeapProfiler_HeapSnapshotOptions,
    HeapProfiler_SamplingFlags, HeapSnapshot, HeapStatsUpdate, OutputStream, OutputStream_WriteResult,
    QueryObjectPredicate,
};
use crate::include::v8_script::{
    Module, Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::weak_callback_type;
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_e6e27, shared_ptr_string};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__string::char_traits::char_traits_u16;
use crate::lib::__vector::vector::vector_string;
use crate::lib::ctype::isalpha;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::span::span_i8;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
    string, strstr_i8_ptr_i8_ptr_f5909,
};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::unordered_set_usize;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::src::api::api::{ToApiHandle_String_, Utils};
use crate::src::base::hashmap::{DefaultAllocationPolicy, HashMap, TemplateHashMapImpl_void_ptr_9936};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpEQImpl_void_ptr_void_ptr,
    CmpGEImpl_usize_i32, CmpGEImpl_usize_usize, CmpGTImpl_i32_i32, CmpLEImpl_i32_i32, CmpLEImpl_i32_usize, V8_Fatal,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::Vector_i8;
use crate::src::builtins::copies::src::base::logging::CmpGEImpl_u32_u32;
use crate::src::codegen::assembler::{AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, allocation_type, kTaggedSize};
use crate::src::copies::base::logging::{
    CmpEQImpl_u32_u32, CmpEQImpl_u32_usize, CmpEQImpl_usize_i32, CmpGEImpl_i32_i32, CmpGTImpl_u32_i32,
    CmpGTImpl_u32_u32, CmpGTImpl_usize_i32, CmpGTImpl_usize_u32, CmpLTImpl_i32_u32, CmpLTImpl_u32_u32,
    CmpNEImpl_i32_i32, CmpNEImpl_i32_isize, CmpNEImpl_u32_u32,
};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_const_Node_ptr_ptr_e16e5;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_AllocationProfile, unique_ptr_AssemblerBuffer, unique_ptr_Node,
};
use crate::src::copies::lib::__optional::optional::optional_ScriptOrigin;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_71f02, vector_Allocation, vector_AllocationTraceNode_ptr, vector_EntrySourceLocation,
    vector_FunctionInfo_ptr, vector_Global_Object, vector_Sample,
};
use crate::src::copies::lib::array::{array_i8_10, array_i8_100};
use crate::src::copies::lib::deque::{
    __deque_iterator_HeapEntry_f72d, deque_HeapEntry, deque_HeapGraphEdge, op_eq___deque_iterator_HeapEntry_f72d_ref,
};
use crate::src::copies::lib::unordered_set::unordered_set_u32;
use crate::src::flags::flags::{FlagList, FlagValue_bool, FlagValue_i32, FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_FeedbackVector, DirectHandle_FixedArray, DirectHandle_JSGlobalProxy,
    DirectHandle_JSObject, DirectHandle_Object, DirectHandle_Script, DirectHandle_SharedFunctionInfo,
    DirectHandle_String_, direct_handle_FeedbackCell_Tagged_FeedbackCell,
};
use crate::src::heap::factory::{Factory, Factory_CodeBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::normal_page::NormalPage;
use crate::src::numbers::conversions::IntToStringView;
use crate::src::objects::casting::{
    Cast_JSFunction_Object_Tagged, Cast_JSFunction_d281, Cast_JSObject_JSPrototype_Tagged,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_Script_HeapObject_Tagged, Cast_String__String__DirectHandle,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::{HeapObject, IsCode_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString};
use crate::src::objects::tagged::{Tagged_JSObject, Tagged_JSReceiver, Tagged_String_, Tagged_Union_String__Undefined};
use crate::src::profiler::allocation_tracker::{
    AddressToTraceMap, AllocationTraceNode, AllocationTraceTree, AllocationTracker,
};
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl, ExternalStringRecorder, HeapEntry, HeapGraphEdge, V8HeapExplorer,
};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CcTest, CcTest_isolate_, CompileRun, LocalContext, v8_num, v8_str};
use crate::test_::cctest::copies::include::v8_persistent_handle::{
    Global_Map, PersistentBase_Array, PersistentBase_Map, Persistent_Array,
};
use crate::test_::cctest::copies::include::v8_weak_callback_info::WeakCallbackInfo_WeakData;
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_string_i8_array_ref_0_i8_array_ref_684_5840d,
    __Cr_make_shared_string_i8_array_ref_0_i8_array_ref_684_8b683, make_shared_usize_0, op_eq_usize, shared_ptr_usize,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{
    unique_ptr_Group, unique_ptr_RegularNode, unique_ptr_RootNode, unique_ptr_WeakData,
};
use crate::test_::cctest::copies::lib::__optional::optional::optional_EntrySourceLocation;
use crate::test_::cctest::copies::lib::initializer_list::initializer_list_fn;
use crate::test_::cctest::copies::src::base::logging::{
    CmpEQImpl_1f0c, CmpEQImpl_4d6a, CmpEQImpl_Local_Object_ref_Local_Value_ref,
    CmpEQImpl_string_view_ref_string_view_ref, CmpNEImpl_1370, base_CmpEQImpl_Type_Type_Type_Type_424_250f3,
    base_CmpEQImpl_Type_Type_Type_Type_424_fb568,
};
use crate::test_::cctest::copies::src::base::vector::{
    ArrayVector_const_i8_ptr_1, ArrayVector_const_i8_ptr_2, ArrayVector_const_i8_ptr_3, ArrayVector_const_i8_ptr_4,
    ArrayVector_const_i8_ptr_5, VectorOf_string, VectorOf_vector_string_ref, Vector_const_i8_ptr,
};
use crate::test_::cctest::copies::src::objects::casting::Cast_JSGlobalProxy_JSReceiver_Handle;
use crate::test_::cctest::copies::src::utils::ostreams::{
    PrintCollection_initializer_list_string, PrintCollection_vector_string, op_shl___wrap_iter_const_string_ptr,
    op_shl_const_string_ptr,
};
use crate::test_::cctest::heap::heap_utils::{
    ForceEvacuationCandidate, InvokeMajorGC, InvokeMemoryReducingMajorGCs, InvokeMinorGC,
    ManualEvacuationCandidatesSelectionScope, ManualGCScope,
};
use crate::test_::cctest::jsonstream_helper::{OneByteResource, TestJSONStream};
use crate::test_::common::copies::src::base::logging::CmpGEImpl_usize_u32;
use crate::test_::shared::copies::include::v8_persistent_handle::{Persistent_Object, Persistent_String_};
use crate::test_::shared::copies::lib::__vector::vector::vector_HeapEntry_ptr;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_string_ref_string_ref, CmpLTImpl_f64_f64};
use crate::third_party::libc__::src::src::string::to_string_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedEntriesDetector {
    pub has_A2: bool,
    pub has_B2: bool,
    pub has_C2: bool,
}

impl NamedEntriesDetector {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_A2: false, has_B2: false, has_C2: false } }

    #[inline]
    pub unsafe fn CheckEntry(this: *mut Self, entry: *mut HeapEntry) {
        if strcmp(HeapEntry::name(entry), c"A2".as_ptr()) == 0 {
            (*this).has_A2 = true;
        }
        if strcmp(HeapEntry::name(entry), c"B2".as_ptr()) == 0 {
            (*this).has_B2 = true;
        }
        if strcmp(HeapEntry::name(entry), c"C2".as_ptr()) == 0 {
            (*this).has_C2 = true;
        }
    }

    #[inline]
    pub unsafe fn CheckAllReachables(this: *mut Self, root: *mut HeapEntry) {
        let mut visited = rt::room!(HashMap);
        HashMap::ctor(
            &raw mut visited,
            TemplateHashMapImpl_void_ptr_9936::kDefaultHashMapCapacity,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        let _visited = rt::guard(&raw mut visited);
        let mut list = vector_HeapEntry_ptr::new();
        let _list = rt::guard(&raw mut list);
        vector_HeapEntry_ptr::push_back(&raw mut list, &raw const root);
        Self::CheckEntry(this, root);
        while !vector_HeapEntry_ptr::empty(&raw const list) {
            let heap_entry = *vector_HeapEntry_ptr::back(&raw mut list);
            vector_HeapEntry_ptr::pop_back(&raw mut list);
            let mut i: i32 = 0;
            while i < HeapEntry::children_count(heap_entry) {
                'next: {
                    let edge = HeapEntry::child(heap_entry, i);
                    if HeapGraphEdge::type_(edge) as i32 == HeapGraphEdge::kShortcut as i32 {
                        break 'next;
                    }
                    let child = HeapGraphEdge::to(edge);
                    let entry = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
                        &raw mut visited.base,
                        &(child as *mut rt::c_void),
                        child as usize as u32,
                    );
                    if !(*entry).value.is_null() {
                        break 'next;
                    }
                    (*entry).value = 1usize as *mut rt::c_void;
                    vector_HeapEntry_ptr::push_back(&raw mut list, &raw const child);
                    Self::CheckEntry(this, child);
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

pub unsafe fn GetName_HeapGraphNode_ptr(node: *const HeapGraphNode) -> *const i8 {
    HeapEntry::name(node as *const HeapEntry)
}

pub unsafe fn GetName(edge: *const crate::include::v8_profiler::HeapGraphEdge) -> *const i8 {
    HeapGraphEdge::name(edge as *const HeapGraphEdge)
}

pub unsafe fn GetSize(node: *const HeapGraphNode) -> usize { HeapEntry::self_size(node as *const HeapEntry) }

pub unsafe fn GetChildByName(node: *const HeapGraphNode, name: *const i8) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(node);
    while i < count {
        let child = crate::include::v8_profiler::HeapGraphEdge::GetToNode(HeapGraphNode::GetChild(node, i));
        if strcmp(name, GetName_HeapGraphNode_ptr(child)) == 0 {
            return child;
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn GetChildByEdgeName(node: *const HeapGraphNode, name: *const i8) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(node);
    while i < count {
        let edge = HeapGraphNode::GetChild(node, i);
        if strcmp(name, GetName(edge)) == 0 {
            return crate::include::v8_profiler::HeapGraphEdge::GetToNode(edge);
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn GetEdgeByChildName(
    node: *const HeapGraphNode,
    name: *const i8,
) -> *const crate::include::v8_profiler::HeapGraphEdge {
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(node);
    while i < count {
        let edge = HeapGraphNode::GetChild(node, i);
        let child = crate::include::v8_profiler::HeapGraphEdge::GetToNode(edge);
        if strcmp(name, GetName_HeapGraphNode_ptr(child)) == 0 {
            return edge;
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<crate::include::v8_profiler::HeapGraphEdge>()
}

pub unsafe fn GetRootChild(snapshot: *const HeapSnapshot, name: *const i8) -> *const HeapGraphNode {
    GetChildByName(HeapSnapshot::GetRoot(snapshot), name)
}

pub unsafe fn GetNativeContext(snapshot: *const HeapSnapshot) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    while i < HeapSnapshot::GetNodesCount(snapshot) {
        {
            let node = HeapSnapshot::GetNode(snapshot, i);
            let mut expected_name_prefix = rt::room!(string);
            string::ctor_0(
                &raw mut expected_name_prefix,
                c"system / NativeContext".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            let _expected_name_prefix = rt::guard(&raw mut expected_name_prefix);
            let mut node_name = rt::room!(string);
            string::ctor_0(&raw mut node_name, GetName_HeapGraphNode_ptr(node), rt::zeroed!(allocator_i8));
            let _node_name = rt::guard(&raw mut node_name);
            if {
                rt::temp!(t_1, string);
                string::substr(t_1.p(), &raw const node_name, 0, string::length(&raw const expected_name_prefix));
                op_eq_i8_char_traits_i8_allocator_i8_string_ref(t_1.live(), &raw const expected_name_prefix)
            } {
                return node;
            }
        }
        i = i.wrapping_add(1);
    }
    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
}

pub unsafe fn GetGlobalObject(snapshot: *const HeapSnapshot, check_global_name: bool) -> *const HeapGraphNode {
    let native_context = GetNativeContext(snapshot);
    let global_obj = GetChildByEdgeName(native_context, c"global_object".as_ptr());
    rt::check!(!global_obj.is_null(), V8_Fatal, c"(global_obj) != nullptr");
    if check_global_name {
        let _cmp: bool = {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"Object".as_ptr(), rt::zeroed!(allocator_i8));
            CmpEQImpl_string_ref_string_ref(t_1.live(), {
                string::substr(
                    t_2.p(),
                    {
                        string::ctor_0(t_3.p(), GetName_HeapGraphNode_ptr(global_obj), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                    0,
                    6,
                );
                t_2.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(\"Object\") == std::string(GetName(global_obj)).substr(0, 6)");
    }
    global_obj
}

pub unsafe fn GetLocation(s: *const HeapSnapshot, node: *const HeapGraphNode) -> optional_EntrySourceLocation {
    let snapshot = s as *const crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let locations: *const vector_EntrySourceLocation =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::locations(snapshot);
    let entry = node as *const HeapEntry;
    for loc in rt::each(
        vector_EntrySourceLocation::begin(locations).__i_,
        vector_EntrySourceLocation::end_const(locations).__i_,
    ) {
        if (*loc).entry_index == HeapEntry::index(entry) {
            return optional_EntrySourceLocation::new_EntrySourceLocation_ref_0(loc);
        }
    }
    optional_EntrySourceLocation::new()
}

pub unsafe fn GetProperty(
    isolate: *mut Isolate,
    node: *const HeapGraphNode,
    type_: HeapGraphEdge_Type,
    name: *const i8,
) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(node);
    while i < count {
        {
            let prop = HeapGraphNode::GetChild(node, i);
            let mut prop_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut prop_name,
                isolate,
                crate::include::v8_profiler::HeapGraphEdge::GetName(prop),
            );
            let _prop_name = rt::guard(&raw mut prop_name);
            if crate::include::v8_profiler::HeapGraphEdge::GetType(prop) as i32 == type_ as i32
                && strcmp(name, String__Utf8Value::op_deref(&raw mut prop_name)) == 0
            {
                return crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop);
            }
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn FindEphemeronEdge(
    isolate: *mut Isolate,
    table: *const HeapGraphNode,
    key: *const HeapGraphNode,
) -> *const crate::include::v8_profiler::HeapGraphEdge {
    let mut key_name = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut key_name, isolate, Local_Value::new_String_(HeapGraphNode::GetName(key)));
    let _key_name = rt::guard(&raw mut key_name);
    let mut prefix = rt::room!(string);
    {
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_5, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"part of key (".as_ptr(), {
                            string::ctor_0(
                                t_4.p(),
                                String__Utf8Value::op_deref(&raw mut key_name),
                                rt::zeroed!(allocator_i8),
                            );
                            t_4.live()
                        });
                        t_3.live()
                    },
                    c" @".as_ptr(),
                );
                t_2.live()
            },
            {
                to_string_u32(t_5.p(), HeapGraphNode::GetId(key));
                t_5.live()
            },
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut prefix,
            t_1.live(),
            c") -> value (".as_ptr(),
        );
    }
    let _prefix = rt::guard(&raw mut prefix);
    let mut suffix = rt::room!(string);
    {
        rt::temp!(t_7, string);
        rt::temp!(t_6, string);
        op_add_i8_char_traits_i8_allocator_i8_3740(t_6.p(), c") pair in WeakMap (table @".as_ptr(), {
            to_string_u32(t_7.p(), HeapGraphNode::GetId(table));
            t_7.live()
        });
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut suffix, t_6.live(), c")".as_ptr());
    }
    let _suffix = rt::guard(&raw mut suffix);
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(table);
    while i < count {
        'next: {
            let prop = HeapGraphNode::GetChild(table, i);
            if crate::include::v8_profiler::HeapGraphEdge::GetType(prop) as i32
                != crate::include::v8_profiler::HeapGraphEdge::kInternal as i32
            {
                break 'next;
            }
            let mut name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut name, isolate, crate::include::v8_profiler::HeapGraphEdge::GetName(prop));
            let _name = rt::guard(&raw mut name);
            let mut name_str = rt::room!(string);
            string::ctor_0(&raw mut name_str, String__Utf8Value::op_deref(&raw mut name), rt::zeroed!(allocator_i8));
            let _name_str = rt::guard(&raw mut name_str);
            if string::find_string_ref(&raw const name_str, &raw const prefix, 0) != usize::MAX
                && string::find_string_ref(&raw const name_str, &raw const suffix, 0) != usize::MAX
            {
                return prop;
            }
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<crate::include::v8_profiler::HeapGraphEdge>()
}

pub unsafe fn GetProperties(ret: *mut vector_string, isolate: *mut Isolate, node: *const HeapGraphNode) {
    let num_children = HeapGraphNode::GetChildrenCount(node);
    vector_string::__Cr_ctor_usize_2dce7(ret, num_children as usize);
    let _properties = rt::guard(ret);
    for i in 0..num_children {
        let prop = HeapGraphNode::GetChild(node, i);
        let mut prop_name = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut prop_name, isolate, crate::include::v8_profiler::HeapGraphEdge::GetName(prop));
        let _prop_name = rt::guard(&raw mut prop_name);
        string::op_assign_i8_ptr(
            vector_string::__Cr_op_index_usize_63c67(ret, i as usize),
            String__Utf8Value::op_deref(&raw mut prop_name),
        );
    }
    sort___wrap_iter_string_ptr(vector_string::__Cr_begin_03773(ret), vector_string::__Cr_end_a9b74(ret));
    _properties.forget();
}

pub unsafe fn CheckProperties(
    isolate: *mut Isolate,
    node: *const HeapGraphNode,
    expected_properties: initializer_list_string,
) {
    let mut properties = rt::room!(vector_string);
    GetProperties(&raw mut properties, isolate, node);
    let _properties = rt::guard(&raw mut properties);
    if VectorOf_vector_string_ref(&raw mut properties).op_eq_string(VectorOf_string(expected_properties)) {
        return;
    }
    rt::large!(full_error, ostringstream);
    ostringstream::ctor(full_error);
    let _full_error = rt::guard(full_error);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_const_string_ptr(
            op_shl_char_traits_i8_i8_ptr(full_error as *mut ostream, c"Expected properties: ".as_ptr()),
            &PrintCollection_initializer_list_string(expected_properties),
        ),
        c"\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl___wrap_iter_const_string_ptr(
            op_shl_char_traits_i8_i8_ptr(full_error as *mut ostream, c"Found properties:    ".as_ptr()),
            &PrintCollection_vector_string(&raw const properties),
        ),
        c"\n".as_ptr(),
    );
    {
        rt::temp!(t_2, string);
        OS::PrintError(
            c"%s\n".as_ptr(),
            rt::va!(string::c_str({
                ostringstream::str__const(t_2.p(), full_error);
                t_2.live()
            })),
        );
    }
    rt::fatal!(V8_Fatal, c"Mismatch in properties")
}

pub unsafe fn HasString(isolate: *mut Isolate, node: *const HeapGraphNode, contents: *const i8) -> bool {
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(node);
    while i < count {
        let prop = HeapGraphNode::GetChild(node, i);
        let dest_node = crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop);
        if HeapGraphNode::GetType(dest_node) as i32 == HeapGraphNode::kString as i32 {
            let mut node_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut node_name,
                isolate,
                Local_Value::new_String_(HeapGraphNode::GetName(dest_node)),
            );
            let _node_name = rt::guard(&raw mut node_name);
            if strcmp(contents, String__Utf8Value::op_deref(&raw mut node_name)) == 0 {
                return true;
            }
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn EnsureNoUninstrumentedInternals(isolate: *mut Isolate, node: *const HeapGraphNode) {
    for i in 0..20i32 {
        rt::large!(buffer, array_i8_10);
        let str_ = IntToStringView(i, Vector_i8::new_i8_10(buffer));
        // GetProperty requires a null-terminated string.
        let internal: *const HeapGraphNode = {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), str_, rt::zeroed!(allocator_i8));
            GetProperty(isolate, node, crate::include::v8_profiler::HeapGraphEdge::kInternal, string::c_str(t_1.live()))
        };
        rt::check!(internal.is_null(), V8_Fatal, c"!internal");
    }
}

// Check that snapshot has no unretained entries except root.
pub unsafe fn ValidateSnapshot(snapshot: *const HeapSnapshot, depth: i32) -> bool {
    let heap_snapshot = snapshot as *mut crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
    let mut visited = rt::room!(HashMap);
    HashMap::ctor(
        &raw mut visited,
        TemplateHashMapImpl_void_ptr_9936::kDefaultHashMapCapacity,
        rt::zeroed!(DefaultAllocationPolicy),
    );
    let _visited = rt::guard(&raw mut visited);
    let edges: *mut deque_HeapGraphEdge =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::edges(heap_snapshot);
    let mut i: usize = 0;
    while i < deque_HeapGraphEdge::size(edges) {
        let entry = TemplateHashMapImpl_void_ptr_9936::LookupOrInsert(
            &raw mut visited.base,
            &(HeapGraphEdge::to(deque_HeapGraphEdge::op_index(edges, i)) as *mut rt::c_void),
            HeapGraphEdge::to(deque_HeapGraphEdge::op_index(edges, i)) as usize as u32,
        );
        let ref_count = (*entry).value as usize as u32;
        (*entry).value = ref_count.wrapping_add(1) as usize as *mut rt::c_void;
        i = i.wrapping_add(1);
    }
    let mut unretained_entries_count: u32 = 0;
    let entries: *mut deque_HeapEntry =
        crate::src::profiler::heap_snapshot_generator::HeapSnapshot::entries(heap_snapshot);
    let mut begin_1 = deque_HeapEntry::begin(entries);
    let end_1 = deque_HeapEntry::end(entries);
    while !op_eq___deque_iterator_HeapEntry_f72d_ref(begin_1, end_1) {
        let entry: *mut HeapEntry = begin_1.op_deref();
        let map_entry = TemplateHashMapImpl_void_ptr_9936::Lookup(
            &raw const visited.base,
            &(entry as *mut rt::c_void),
            entry as usize as u32,
        );
        if map_entry.is_null() && HeapEntry::id(entry) != 1 {
            HeapEntry::Print(entry, c"entry with no retainer".as_ptr(), rt::EMPTY.as_ptr(), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        __deque_iterator_HeapEntry_f72d::op_inc(&raw mut begin_1);
    }
    unretained_entries_count == 0
}

pub unsafe fn EndsWith(a: *const i8, b: *const i8) -> bool {
    let length_a: usize = rt::strlen(a);
    let length_b: usize = rt::strlen(b);
    length_a >= length_b && strcmp(a.add(length_a).offset((length_b as isize).wrapping_neg()), b) == 0
}

pub unsafe fn TestHeapSnapshot() {
    let mut env2 = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env2,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env2 = rt::guard(&raw mut env2);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env2)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env2));
    CompileRun(c"function A2() {}\nfunction B2(x) { return function() { return typeof x; }; }\nfunction C2(x) { this.x1 = x; this.x2 = x; this[1] = x; }\nvar a2 = new A2();\nvar b2_1 = new B2(a2), b2_2 = new B2(a2);\nvar c2 = new C2(a2);".as_ptr());
    let snapshot_env2 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot_env2, 3), V8_Fatal, c"ValidateSnapshot(snapshot_env2)");
    let global_env2 = GetGlobalObject(snapshot_env2, true);
    // Verify, that JS global object of env2 has '..2' properties.
    let a2_node = GetProperty(
        LocalContext::isolate(&raw const env2),
        global_env2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a2".as_ptr(),
    );
    rt::check!(!a2_node.is_null(), V8_Fatal, c"a2_node");
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env2),
            global_env2,
            crate::include::v8_profiler::HeapGraphEdge::kProperty,
            c"b2_1".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"b2_1\")"
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env2),
            global_env2,
            crate::include::v8_profiler::HeapGraphEdge::kProperty,
            c"b2_2".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"b2_2\")"
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env2),
            global_env2,
            crate::include::v8_profiler::HeapGraphEdge::kProperty,
            c"c2".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"c2\")"
    );
    let mut det = NamedEntriesDetector::new();
    NamedEntriesDetector::CheckAllReachables(&raw mut det, global_env2 as *mut HeapEntry);
    rt::check!(det.has_A2, V8_Fatal, c"det.has_A2");
    rt::check!(det.has_B2, V8_Fatal, c"det.has_B2");
    rt::check!(det.has_C2, V8_Fatal, c"det.has_C2");
}

pub static register_test_HeapSnapshot: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshot() {
    CcTest::ctor(
        register_test_HeapSnapshot.p(),
        Some(TestHeapSnapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshot.p());
}

pub unsafe fn TestHeapSnapshotLocations() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function X(a) { return function() { return a; } }\nfunction* getid() { yield 1; }\nclass A {}\nvar x = X(1);\nvar g = getid();\nvar o = new A();".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let x = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"x".as_ptr(),
    );
    rt::check!(!x.is_null(), V8_Fatal, c"x");
    let mut x_loc = GetLocation(snapshot, x);
    rt::check!(optional_EntrySourceLocation::to_bool(&raw const x_loc), V8_Fatal, c"x_loc");
    let _cmp = CmpEQImpl_i32_i32(0, (*optional_EntrySourceLocation::op_arrow(&raw mut x_loc)).line);
    rt::check!(_cmp, V8_Fatal, c"0 == x_loc->line");
    let _cmp = CmpEQImpl_i32_i32(31, (*optional_EntrySourceLocation::op_arrow(&raw mut x_loc)).col);
    rt::check!(_cmp, V8_Fatal, c"31 == x_loc->col");
    let g = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"g".as_ptr(),
    );
    rt::check!(!x.is_null(), V8_Fatal, c"x");
    let mut g_loc = GetLocation(snapshot, g);
    rt::check!(optional_EntrySourceLocation::to_bool(&raw const g_loc), V8_Fatal, c"g_loc");
    let _cmp = CmpEQImpl_i32_i32(1, (*optional_EntrySourceLocation::op_arrow(&raw mut g_loc)).line);
    rt::check!(_cmp, V8_Fatal, c"1 == g_loc->line");
    let _cmp = CmpEQImpl_i32_i32(15, (*optional_EntrySourceLocation::op_arrow(&raw mut g_loc)).col);
    rt::check!(_cmp, V8_Fatal, c"15 == g_loc->col");
    let o = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"o".as_ptr(),
    );
    rt::check!(!x.is_null(), V8_Fatal, c"x");
    let mut o_loc = GetLocation(snapshot, o);
    rt::check!(optional_EntrySourceLocation::to_bool(&raw const o_loc), V8_Fatal, c"o_loc");
    let _cmp = CmpEQImpl_i32_i32(2, (*optional_EntrySourceLocation::op_arrow(&raw mut o_loc)).line);
    rt::check!(_cmp, V8_Fatal, c"2 == o_loc->line");
    let _cmp = CmpEQImpl_i32_i32(0, (*optional_EntrySourceLocation::op_arrow(&raw mut o_loc)).col);
    rt::check!(_cmp, V8_Fatal, c"0 == o_loc->col");
}

pub static register_test_HeapSnapshotLocations: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotLocations() {
    CcTest::ctor(
        register_test_HeapSnapshotLocations.p(),
        Some(TestHeapSnapshotLocations),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotLocations".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotLocations.p());
}

pub unsafe fn TestHeapSnapshotObjectSizes() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    //   -a-> X1 --a
    // x -b-> X2 <-|
    CompileRun(c"function X(a, b) { this.a = a; this.b = b; }\nx = new X(new X(), new X());\ndummy = new X();\n(function() { x.a.a = x.b; })();".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let x = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"x".as_ptr(),
    );
    rt::check!(!x.is_null(), V8_Fatal, c"x");
    let x1 = GetProperty(
        LocalContext::isolate(&raw const env),
        x,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!x1.is_null(), V8_Fatal, c"x1");
    let x2 = GetProperty(
        LocalContext::isolate(&raw const env),
        x,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"b".as_ptr(),
    );
    rt::check!(!x2.is_null(), V8_Fatal, c"x2");
    let _cmp = CmpNEImpl_i32_i32(0, HeapGraphNode::GetShallowSize(x) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 != static_cast<int>(x->GetShallowSize())");
    let _cmp = CmpNEImpl_i32_i32(0, HeapGraphNode::GetShallowSize(x1) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 != static_cast<int>(x1->GetShallowSize())");
    let _cmp = CmpNEImpl_i32_i32(0, HeapGraphNode::GetShallowSize(x2) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 != static_cast<int>(x2->GetShallowSize())");
}

pub static register_test_HeapSnapshotObjectSizes: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotObjectSizes() {
    CcTest::ctor(
        register_test_HeapSnapshotObjectSizes.p(),
        Some(TestHeapSnapshotObjectSizes),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotObjectSizes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotObjectSizes.p());
}

pub unsafe fn TestBoundFunctionInSnapshot() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function myFunction(a, b) { this.a = a; this.b = b; }\nfunction AAAAA() {}\nboundFunction = myFunction.bind(new AAAAA(), 20, new Number(12)); \n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let f = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"boundFunction".as_ptr(),
    );
    rt::check!(!f.is_null(), V8_Fatal, c"f");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"native_bind".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(f))
        )),
        V8_Fatal,
        c"v8_str(\"native_bind\")->Equals(env.local(), f->GetName()).FromJust()"
    );
    let bindings = GetProperty(
        LocalContext::isolate(&raw const env),
        f,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"bindings".as_ptr(),
    );
    rt::check!(!bindings.is_null(), V8_Fatal, c"bindings");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kArray, HeapGraphNode::GetType(bindings));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kArray == bindings->GetType()");
    let _cmp = CmpEQImpl_i32_i32(1, HeapGraphNode::GetChildrenCount(bindings));
    rt::check!(_cmp, V8_Fatal, c"1 == bindings->GetChildrenCount()");
    let bound_this = GetProperty(
        LocalContext::isolate(&raw const env),
        f,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"bound_this".as_ptr(),
    );
    rt::check!(!bound_this.is_null(), V8_Fatal, c"bound_this");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(bound_this));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == bound_this->GetType()");
    let bound_function = GetProperty(
        LocalContext::isolate(&raw const env),
        f,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"bound_function".as_ptr(),
    );
    rt::check!(!bound_function.is_null(), V8_Fatal, c"bound_function");
    let _cmp =
        base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kClosure, HeapGraphNode::GetType(bound_function));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kClosure == bound_function->GetType()");
    let bound_argument = GetProperty(
        LocalContext::isolate(&raw const env),
        f,
        crate::include::v8_profiler::HeapGraphEdge::kShortcut,
        c"bound_argument_1".as_ptr(),
    );
    rt::check!(!bound_argument.is_null(), V8_Fatal, c"bound_argument");
    let _cmp =
        base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(bound_argument));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == bound_argument->GetType()");
}

pub static register_test_BoundFunctionInSnapshot: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BoundFunctionInSnapshot() {
    CcTest::ctor(
        register_test_BoundFunctionInSnapshot.p(),
        Some(TestBoundFunctionInSnapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"BoundFunctionInSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BoundFunctionInSnapshot.p());
}

pub unsafe fn TestHeapSnapshotEntryChildren() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function A() { }\na = new A;".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(global);
    while i < count {
        let prop = HeapGraphNode::GetChild(global, i);
        let _cmp = CmpEQImpl_4d6a(global, crate::include::v8_profiler::HeapGraphEdge::GetFromNode(prop));
        rt::check!(_cmp, V8_Fatal, c"global == prop->GetFromNode()");
        i = i.wrapping_add(1);
    }
    let a = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a.is_null(), V8_Fatal, c"a");
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(a);
    while i < count {
        let prop = HeapGraphNode::GetChild(a, i);
        let _cmp = CmpEQImpl_4d6a(a, crate::include::v8_profiler::HeapGraphEdge::GetFromNode(prop));
        rt::check!(_cmp, V8_Fatal, c"a == prop->GetFromNode()");
        i = i.wrapping_add(1);
    }
}

pub static register_test_HeapSnapshotEntryChildren: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotEntryChildren() {
    CcTest::ctor(
        register_test_HeapSnapshotEntryChildren.p(),
        Some(TestHeapSnapshotEntryChildren),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotEntryChildren".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotEntryChildren.p());
}

pub unsafe fn TestHeapSnapshotCodeObjects() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function lazy(x) { return x - 1; }\nfunction compiled(x) { ()=>x; return x + 1; }\nvar anonymous = (function() { return function() { return 0; } })();\ncompiled(1)".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let compiled = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"compiled".as_ptr(),
    );
    rt::check!(!compiled.is_null(), V8_Fatal, c"compiled");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kClosure, HeapGraphNode::GetType(compiled));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kClosure == compiled->GetType()");
    let lazy = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"lazy".as_ptr(),
    );
    rt::check!(!lazy.is_null(), V8_Fatal, c"lazy");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kClosure, HeapGraphNode::GetType(lazy));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kClosure == lazy->GetType()");
    let anonymous = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"anonymous".as_ptr(),
    );
    rt::check!(!anonymous.is_null(), V8_Fatal, c"anonymous");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kClosure, HeapGraphNode::GetType(anonymous));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kClosure == anonymous->GetType()");
    let mut anonymous_name = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut anonymous_name,
        LocalContext::isolate(&raw const env),
        Local_Value::new_String_(HeapGraphNode::GetName(anonymous)),
    );
    let _anonymous_name = rt::guard(&raw mut anonymous_name);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(rt::EMPTY.as_ptr(), String__Utf8Value::op_deref(&raw mut anonymous_name)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", *anonymous_name)");
    // Find references to shared function info.
    let compiled_sfi = GetProperty(
        LocalContext::isolate(&raw const env),
        compiled,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"shared".as_ptr(),
    );
    rt::check!(!compiled_sfi.is_null(), V8_Fatal, c"compiled_sfi");
    let lazy_sfi = GetProperty(
        LocalContext::isolate(&raw const env),
        lazy,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"shared".as_ptr(),
    );
    rt::check!(!lazy_sfi.is_null(), V8_Fatal, c"lazy_sfi");
    // Verify that non-compiled function doesn't contain references to "x"
    // literal, while compiled function does. The scope info is stored in
    // ScopeInfo objects attached to the SharedFunctionInfo.
    let mut compiled_references_x: bool = false;
    let mut lazy_references_x: bool = false;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(compiled_sfi);
    while i < count {
        let prop = HeapGraphNode::GetChild(compiled_sfi, i);
        let node = crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop);
        if HeapGraphNode::GetType(node) as i32 == HeapGraphNode::kCode as i32
            && strcmp(c"system / ScopeInfo".as_ptr(), GetName_HeapGraphNode_ptr(node)) == 0
        {
            if HasString(LocalContext::isolate(&raw const env), node, c"x".as_ptr()) {
                compiled_references_x = true;
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(lazy_sfi);
    while i < count {
        let prop = HeapGraphNode::GetChild(lazy_sfi, i);
        let node = crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop);
        if HeapGraphNode::GetType(node) as i32 == HeapGraphNode::kCode as i32
            && strcmp(c"system / ScopeInfo".as_ptr(), GetName_HeapGraphNode_ptr(node)) == 0
        {
            if HasString(LocalContext::isolate(&raw const env), node, c"x".as_ptr()) {
                lazy_references_x = true;
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    rt::check!(compiled_references_x, V8_Fatal, c"compiled_references_x");
    if (*v8_flags.p()).lazy.to_bool() {
        rt::check!(!lazy_references_x, V8_Fatal, c"!lazy_references_x");
    }
}

pub static register_test_HeapSnapshotCodeObjects: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotCodeObjects() {
    CcTest::ctor(
        register_test_HeapSnapshotCodeObjects.p(),
        Some(TestHeapSnapshotCodeObjects),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotCodeObjects".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotCodeObjects.p());
}

pub unsafe fn TestHeapSnapshotHeapNumbers() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"a = 1;    // a is Smi\nb = 2.5;  // b is HeapNumber".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let a = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a.is_null(), V8_Fatal, c"a");
    let _cmp = CmpEQImpl_i32_i32(1, HeapGraphNode::GetChildrenCount(a));
    rt::check!(_cmp, V8_Fatal, c"1 == a->GetChildrenCount()");
    let mut value_a = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut value_a,
        CcTest::isolate(),
        Local_Value::new_String_(HeapGraphNode::GetName(crate::include::v8_profiler::HeapGraphEdge::GetToNode(
            HeapGraphNode::GetChild(a, 0),
        ))),
    );
    let _value_a = rt::guard(&raw mut value_a);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"1".as_ptr(), String__Utf8Value::op_deref(&raw mut value_a)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", *value_a)");
    let b = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"b".as_ptr(),
    );
    rt::check!(!b.is_null(), V8_Fatal, c"b");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kHeapNumber, HeapGraphNode::GetType(b));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kHeapNumber == b->GetType()");
}

pub static register_test_HeapSnapshotHeapNumbers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotHeapNumbers() {
    CcTest::ctor(
        register_test_HeapSnapshotHeapNumbers.p(),
        Some(TestHeapSnapshotHeapNumbers),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotHeapNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotHeapNumbers.p());
}

pub unsafe fn TestHeapSnapshotHeapNumbersCaptureNumericValue() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"a = 1;    // a is Smi\nb = 2.5;  // b is HeapNumber".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        std::ptr::null_mut::<HeapProfiler_ContextNameResolver>(),
        true,
        true,
    );
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let a = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a.is_null(), V8_Fatal, c"a");
    let _cmp = CmpEQImpl_i32_i32(1, HeapGraphNode::GetChildrenCount(a));
    rt::check!(_cmp, V8_Fatal, c"1 == a->GetChildrenCount()");
    let mut value_a = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut value_a,
        CcTest::isolate(),
        Local_Value::new_String_(HeapGraphNode::GetName(crate::include::v8_profiler::HeapGraphEdge::GetToNode(
            HeapGraphNode::GetChild(a, 0),
        ))),
    );
    let _value_a = rt::guard(&raw mut value_a);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"1".as_ptr(), String__Utf8Value::op_deref(&raw mut value_a)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", *value_a)");
    let b = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"b".as_ptr(),
    );
    rt::check!(!b.is_null(), V8_Fatal, c"b");
    let _cmp = CmpEQImpl_i32_i32(2, HeapGraphNode::GetChildrenCount(b));
    rt::check!(_cmp, V8_Fatal, c"2 == b->GetChildrenCount()");
    let mut value_b = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut value_b,
        CcTest::isolate(),
        Local_Value::new_String_(HeapGraphNode::GetName(crate::include::v8_profiler::HeapGraphEdge::GetToNode(
            HeapGraphNode::GetChild(b, 0),
        ))),
    );
    let _value_b = rt::guard(&raw mut value_b);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"2.5".as_ptr(), String__Utf8Value::op_deref(&raw mut value_b)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2.5\", *value_b)");
}

pub static register_test_HeapSnapshotHeapNumbersCaptureNumericValue: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotHeapNumbersCaptureNumericValue() {
    CcTest::ctor(
        register_test_HeapSnapshotHeapNumbersCaptureNumericValue.p(),
        Some(TestHeapSnapshotHeapNumbersCaptureNumericValue),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotHeapNumbersCaptureNumericValue".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotHeapNumbersCaptureNumericValue.p());
}

pub unsafe fn TestHeapSnapshotHeapBigInts() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"a = 1n;b = Object(BigInt(2))".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let a = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a.is_null(), V8_Fatal, c"a");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kBigInt, HeapGraphNode::GetType(a));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kBigInt == a->GetType()");
    let b = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"b".as_ptr(),
    );
    rt::check!(!b.is_null(), V8_Fatal, c"b");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(b));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == b->GetType()");
}

pub static register_test_HeapSnapshotHeapBigInts: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotHeapBigInts() {
    CcTest::ctor(
        register_test_HeapSnapshotHeapBigInts.p(),
        Some(TestHeapSnapshotHeapBigInts),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotHeapBigInts".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotHeapBigInts.p());
}

pub unsafe fn TestHeapSnapshotSlicedString() {
    if !FlagValues::string_slices.to_bool() {
        return;
    }
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"parent_string = \"123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.\";child_string = parent_string.slice(100);".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let parent_string = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"parent_string".as_ptr(),
    );
    rt::check!(!parent_string.is_null(), V8_Fatal, c"parent_string");
    let child_string = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"child_string".as_ptr(),
    );
    rt::check!(!child_string.is_null(), V8_Fatal, c"child_string");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(
        HeapGraphNode::kSlicedString,
        HeapGraphNode::GetType(child_string),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kSlicedString == child_string->GetType()");
    let parent = GetProperty(
        LocalContext::isolate(&raw const env),
        child_string,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"parent".as_ptr(),
    );
    let _cmp = CmpEQImpl_4d6a(parent_string, parent);
    rt::check!(_cmp, V8_Fatal, c"parent_string == parent");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
}

pub static register_test_HeapSnapshotSlicedString: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotSlicedString() {
    CcTest::ctor(
        register_test_HeapSnapshotSlicedString.p(),
        Some(TestHeapSnapshotSlicedString),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotSlicedString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotSlicedString.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceNotReportingSize {
    pub base: String__ExternalStringResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceNotReportingSize_vtable {
    pub destroy: unsafe fn(*mut StringResourceNotReportingSize),
    pub delete: unsafe fn(*mut StringResourceNotReportingSize),
    pub IsCacheable: unsafe fn(*const StringResourceNotReportingSize) -> bool,
    pub Unaccount: unsafe fn(*mut StringResourceNotReportingSize, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const StringResourceNotReportingSize) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const StringResourceNotReportingSize,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut StringResourceNotReportingSize),
    pub Lock: unsafe fn(*const StringResourceNotReportingSize),
    pub Unlock: unsafe fn(*const StringResourceNotReportingSize),
    pub data: unsafe fn(*const StringResourceNotReportingSize) -> *const u16,
    pub length: unsafe fn(*const StringResourceNotReportingSize) -> usize,
}

pub static StringResourceNotReportingSize_VTABLE: rt::Const<(rt::VTable<StringResourceNotReportingSize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringResourceNotReportingSize_vtable {
            destroy: StringResourceNotReportingSize::dtor,
            delete: |p0| unsafe {
                StringResourceNotReportingSize::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: StringResourceNotReportingSize::data,
            length: StringResourceNotReportingSize::length,
        },
    },));

impl StringResourceNotReportingSize {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalStringResource::new() };
        this.base.base.vptr = &raw const StringResourceNotReportingSize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }
}

pub static StringResourceNotReportingSize_kString: rt::Const<[u16; 35]> =
    rt::Const::new(rt::utf16("external string not reporting size"));

impl StringResourceNotReportingSize {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { StringResourceNotReportingSize_kString.p() as *const u16 }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize {
        char_traits_u16::length(StringResourceNotReportingSize_kString.p() as *const u16)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceReportingSize {
    pub base: String__ExternalOneByteStringResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceReportingSize_vtable {
    pub destroy: unsafe fn(*mut StringResourceReportingSize),
    pub delete: unsafe fn(*mut StringResourceReportingSize),
    pub IsCacheable: unsafe fn(*const StringResourceReportingSize) -> bool,
    pub Unaccount: unsafe fn(*mut StringResourceReportingSize, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const StringResourceReportingSize) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const StringResourceReportingSize,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut StringResourceReportingSize),
    pub Lock: unsafe fn(*const StringResourceReportingSize),
    pub Unlock: unsafe fn(*const StringResourceReportingSize),
    pub data: unsafe fn(*const StringResourceReportingSize) -> *const i8,
    pub length: unsafe fn(*const StringResourceReportingSize) -> usize,
}

pub static StringResourceReportingSize_VTABLE: rt::Const<(rt::VTable<StringResourceReportingSize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringResourceReportingSize_vtable {
            destroy: StringResourceReportingSize::dtor,
            delete: |p0| unsafe {
                StringResourceReportingSize::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: StringResourceReportingSize::EstimateMemoryUsage,
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: StringResourceReportingSize::data,
            length: StringResourceReportingSize::length,
        },
    },));

impl StringResourceReportingSize {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new() };
        this.base.base.vptr = &raw const StringResourceReportingSize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }
}

pub static StringResourceReportingSize_kString: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"external string reporting size"));

impl StringResourceReportingSize {
    pub const kMemoryUsage: usize = 5;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { StringResourceReportingSize_kString.p() as *const i8 }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { 30 }

    #[inline]
    pub unsafe fn EstimateMemoryUsage(this: *const Self) -> usize { Self::kMemoryUsage }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceWithSecondaryStorage {
    pub base: String__ExternalOneByteStringResource,
    pub data_: shared_ptr_string,
    pub other_data_: shared_ptr_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceWithSecondaryStorage_vtable {
    pub destroy: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub delete: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub IsCacheable: unsafe fn(*const StringResourceWithSecondaryStorage) -> bool,
    pub Unaccount: unsafe fn(*mut StringResourceWithSecondaryStorage, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const StringResourceWithSecondaryStorage) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const StringResourceWithSecondaryStorage,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub Lock: unsafe fn(*const StringResourceWithSecondaryStorage),
    pub Unlock: unsafe fn(*const StringResourceWithSecondaryStorage),
    pub data: unsafe fn(*const StringResourceWithSecondaryStorage) -> *const i8,
    pub length: unsafe fn(*const StringResourceWithSecondaryStorage) -> usize,
}

pub static StringResourceWithSecondaryStorage_VTABLE: rt::Const<(
    rt::VTable<StringResourceWithSecondaryStorage_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringResourceWithSecondaryStorage_vtable {
        destroy: StringResourceWithSecondaryStorage::dtor,
        delete: |p0| unsafe {
            StringResourceWithSecondaryStorage::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: StringResourceWithSecondaryStorage::EstimateMemoryUsage,
        EstimateSharedMemoryUsage: StringResourceWithSecondaryStorage::EstimateSharedMemoryUsage,
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: StringResourceWithSecondaryStorage::data,
        length: StringResourceWithSecondaryStorage::length,
    },
},));

impl StringResourceWithSecondaryStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const StringResourceWithSecondaryStorage_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_usize::dtor(&raw mut (*this).other_data_);
        shared_ptr_string::dtor(&raw mut (*this).data_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(mut data: shared_ptr_string, mut other_data: shared_ptr_usize) -> Self {
        let _data = rt::guard(&raw mut data);
        let _other_data = rt::guard(&raw mut other_data);
        let mut this = Self {
            base: String__ExternalOneByteStringResource::new(),
            data_: shared_ptr_string::__Cr_new_shared_ptr_string_ref_654b5(&raw mut data),
            other_data_: shared_ptr_usize::__Cr_new_shared_ptr_usize_ref_7c0d5(&raw mut other_data),
        };
        this.base.base.vptr = &raw const StringResourceWithSecondaryStorage_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { string::c_str((*this).data_.op_arrow()) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { string::size((*this).data_.op_arrow()) }

    #[inline]
    pub unsafe fn EstimateMemoryUsage(this: *const Self) -> usize { size_of::<Self>() }

    #[inline]
    pub unsafe fn EstimateSharedMemoryUsage(
        this: *const Self,
        recorder: *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ) {
        ExternalStringRecorder::RecordSharedMemoryUsage(
            recorder as *mut ExternalStringRecorder,
            (*this).data_.get() as *const rt::c_void,
            size_of::<string>().wrapping_add(Self::length(this)),
        );
        if !op_eq_usize((*this).other_data_, std::ptr::null_mut::<rt::c_void>()) {
            ExternalStringRecorder::RecordSharedMemoryUsage(
                recorder as *mut ExternalStringRecorder,
                (*this).other_data_.get() as *const rt::c_void,
                size_of::<usize>(),
            );
        }
    }
}

pub unsafe fn TestHeapSnapshotExternalString() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let mut f =
        Local_Function::Cast_Value(CompileRun(c"(function (name, value) { globalThis[name] = value; })".as_ptr()));
    let add_global = TestHeapSnapshotExternalString_Lambda { f: &raw mut f, env: &raw mut env };
    TestHeapSnapshotExternalString_Lambda::call(
        &raw const add_global,
        v8_str(TestHeapSnapshotExternalString_kPropertyName1.p() as *const i8),
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalTwoByte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceNotReportingSize>()) as *mut StringResourceNotReportingSize,
                StringResourceNotReportingSize::new(),
            ) as *mut String__ExternalStringResource,
        ))),
    );
    TestHeapSnapshotExternalString_Lambda::call(
        &raw const add_global,
        v8_str(TestHeapSnapshotExternalString_kPropertyName2.p() as *const i8),
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceReportingSize>()) as *mut StringResourceReportingSize,
                StringResourceReportingSize::new(),
            ) as *mut String__ExternalOneByteStringResource,
        ))),
    );
    let mut shared_content_1 =
        __Cr_make_shared_string_i8_array_ref_0_i8_array_ref_684_5840d(c"a shared string".as_ptr() as *const [i8; 16]);
    let _shared_content_1 = rt::guard(&raw mut shared_content_1);
    let mut shared_content_2 = __Cr_make_shared_string_i8_array_ref_0_i8_array_ref_684_8b683(
        c"another shared string".as_ptr() as *const [i8; 22],
    );
    let _shared_content_2 = rt::guard(&raw mut shared_content_2);
    let mut shared_number = make_shared_usize_0();
    let _shared_number = rt::guard(&raw mut shared_number);
    TestHeapSnapshotExternalString_Lambda::call(
        &raw const add_global,
        v8_str(TestHeapSnapshotExternalString_kPropertyName3.p() as *const i8),
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                    as *mut StringResourceWithSecondaryStorage,
                StringResourceWithSecondaryStorage::new(
                    shared_ptr_string::__Cr_new_shared_ptr_string_ref_7bded(shared_content_1),
                    shared_ptr_usize::__Cr_new_shared_ptr_usize_ref_71416(shared_number),
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ))),
    );
    TestHeapSnapshotExternalString_Lambda::call(
        &raw const add_global,
        v8_str(TestHeapSnapshotExternalString_kPropertyName4.p() as *const i8),
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                    as *mut StringResourceWithSecondaryStorage,
                StringResourceWithSecondaryStorage::new(
                    shared_ptr_string::__Cr_new_shared_ptr_string_ref_7bded(shared_content_1),
                    shared_ptr_usize::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ))),
    );
    TestHeapSnapshotExternalString_Lambda::call(
        &raw const add_global,
        v8_str(TestHeapSnapshotExternalString_kPropertyName5.p() as *const i8),
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                    as *mut StringResourceWithSecondaryStorage,
                StringResourceWithSecondaryStorage::new(
                    shared_ptr_string::__Cr_new_shared_ptr_string_ref_7bded(shared_content_2),
                    shared_ptr_usize::__Cr_new_shared_ptr_usize_ref_71416(shared_number),
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ))),
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let string_1 = GetProperty(
        isolate,
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        TestHeapSnapshotExternalString_kPropertyName1.p() as *const i8,
    );
    rt::check!(!string_1.is_null(), V8_Fatal, c"string_1");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_1),
        size_of::<ExternalTwoByteString>().wrapping_add(2usize.wrapping_mul(34)),
    );
    rt::check!(_cmp, V8_Fatal, c"GetSize(string_1) == sizeof(i::ExternalTwoByteString) + 2 * strlen(StringResourceNotReportingSize::kNarrowString)");
    let string_2 = GetProperty(
        isolate,
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        TestHeapSnapshotExternalString_kPropertyName2.p() as *const i8,
    );
    rt::check!(!string_2.is_null(), V8_Fatal, c"string_2");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_2),
        size_of::<ExternalOneByteString>() + StringResourceReportingSize::kMemoryUsage,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"GetSize(string_2) == sizeof(i::ExternalOneByteString) + StringResourceReportingSize::kMemoryUsage"
    );
    let string_3 = GetProperty(
        isolate,
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        TestHeapSnapshotExternalString_kPropertyName3.p() as *const i8,
    );
    rt::check!(!string_3.is_null(), V8_Fatal, c"string_3");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_3),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"GetSize(string_3) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_3_data = GetProperty(
        isolate,
        string_3,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"1 / backing_store".as_ptr(),
    );
    rt::check!(!string_3_data.is_null(), V8_Fatal, c"string_3_data");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_3_data),
        size_of::<string>().wrapping_add(string::size(shared_content_1.op_arrow())),
    );
    rt::check!(_cmp, V8_Fatal, c"GetSize(string_3_data) == sizeof(std::string) + shared_content_1->size()");
    let string_3_other_data = GetProperty(
        isolate,
        string_3,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"2 / backing_store".as_ptr(),
    );
    rt::check!(!string_3_other_data.is_null(), V8_Fatal, c"string_3_other_data");
    let _cmp = CmpEQImpl_usize_usize(GetSize(string_3_other_data), size_of::<usize>());
    rt::check!(_cmp, V8_Fatal, c"GetSize(string_3_other_data) == sizeof(size_t)");
    let string_4 = GetProperty(
        isolate,
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        TestHeapSnapshotExternalString_kPropertyName4.p() as *const i8,
    );
    rt::check!(!string_4.is_null(), V8_Fatal, c"string_4");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_4),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"GetSize(string_4) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_4_data = GetProperty(
        isolate,
        string_4,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"1 / backing_store".as_ptr(),
    );
    let _cmp = CmpEQImpl_4d6a(string_3_data, string_4_data);
    rt::check!(_cmp, V8_Fatal, c"string_3_data == string_4_data");
    let string_4_other_data = GetProperty(
        isolate,
        string_4,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"2 / backing_store".as_ptr(),
    );
    rt::check!(string_4_other_data.is_null(), V8_Fatal, c"(string_4_other_data) == nullptr");
    let string_5 = GetProperty(
        isolate,
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        TestHeapSnapshotExternalString_kPropertyName5.p() as *const i8,
    );
    rt::check!(!string_5.is_null(), V8_Fatal, c"string_5");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_5),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"GetSize(string_5) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_5_data = GetProperty(
        isolate,
        string_5,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"1 / backing_store".as_ptr(),
    );
    rt::check!(!string_5_data.is_null(), V8_Fatal, c"string_5_data");
    let _cmp = CmpEQImpl_usize_usize(
        GetSize(string_5_data),
        size_of::<string>().wrapping_add(string::size(shared_content_2.op_arrow())),
    );
    rt::check!(_cmp, V8_Fatal, c"GetSize(string_5_data) == sizeof(std::string) + shared_content_2->size()");
    let string_5_other_data = GetProperty(
        isolate,
        string_5,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"2 / backing_store".as_ptr(),
    );
    let _cmp = CmpEQImpl_4d6a(string_3_other_data, string_5_other_data);
    rt::check!(_cmp, V8_Fatal, c"string_3_other_data == string_5_other_data");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
}

pub static register_test_HeapSnapshotExternalString: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotExternalString() {
    CcTest::ctor(
        register_test_HeapSnapshotExternalString.p(),
        Some(TestHeapSnapshotExternalString),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotExternalString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotExternalString.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotExternalString_Lambda {
    pub f: *mut Local_Function,
    pub env: *mut LocalContext,
}

impl TestHeapSnapshotExternalString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, name: Local_String_, value: Local_Value) {
        let mut args: [Local_Value; 2] = [Local_Value::new_String_(name), value];
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow((*this).f),
            LocalContext::local((*this).env),
            Local_Value::new_Object(Context::Global(LocalContext::op_arrow((*this).env))),
            2,
            &raw mut args as *mut Local_Value,
        ));
    }
}

pub static TestHeapSnapshotExternalString_kPropertyName1: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"first external string"));

pub static TestHeapSnapshotExternalString_kPropertyName2: rt::Const<[i8; 23]> =
    rt::Const::new(rt::chars(b"second external string"));

pub static TestHeapSnapshotExternalString_kPropertyName3: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"third external string"));

pub static TestHeapSnapshotExternalString_kPropertyName4: rt::Const<[i8; 23]> =
    rt::Const::new(rt::chars(b"fourth external string"));

pub static TestHeapSnapshotExternalString_kPropertyName5: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"fifth external string"));

// TODO(https://crbug.com/333672197): remove.
pub unsafe fn GetHiddenPrototype(isolate: *mut Isolate, global_proxy: Local_Object) -> Local_Object {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let i_global_proxy = DirectHandle_JSGlobalProxy::new_JSGlobalProxy(Cast_JSGlobalProxy_JSReceiver_Handle(
        Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&raw const global_proxy), false),
        SourceLocation::CurrentIfDebug(),
    ));
    let global = DirectHandle_JSObject::new_Tagged_JSObject(
        Cast_JSObject_JSPrototype_Tagged(
            Map::prototype(
                HeapObject::map(&raw const (*i_global_proxy.op_arrow().op_arrow().op_arrow()).base.base.base.base.base)
                    .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        i_isolate,
    );
    Utils::ToLocal_DirectHandle_JSObject(global)
}

pub unsafe fn TestHeapSnapshotConsString() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const global_template), 1);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        global_template,
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let global_proxy = Context::Global(LocalContext::op_arrow(&raw mut env));
    let _cmp = CmpEQImpl_i32_i32(1, Object::InternalFieldCount(Local_Object::op_arrow(&raw const global_proxy)));
    rt::check!(_cmp, V8_Fatal, c"1 == global_proxy->InternalFieldCount()");
    let global = GetHiddenPrototype(isolate, global_proxy);
    let _cmp = CmpEQImpl_i32_i32(1, Object::InternalFieldCount(Local_Object::op_arrow(&raw const global)));
    rt::check!(_cmp, V8_Fatal, c"1 == global->InternalFieldCount()");
    let factory = crate::src::execution::isolate::Isolate::factory(CcTest::i_isolate());
    let first = Factory::NewStringFromStaticChars_11(
        factory,
        c"0123456789".as_ptr() as *const [i8; 11],
        allocation_type::kYoung,
    );
    let second = Factory::NewStringFromStaticChars_11(
        factory,
        c"0123456789".as_ptr() as *const [i8; 11],
        allocation_type::kYoung,
    );
    let cons_string = DirectHandle_String_::new_String_(
        FactoryBase_Factory::NewConsString_Handle(
            factory as *mut FactoryBase_Factory,
            first,
            second,
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    Object::SetInternalField(
        Local_Object::op_arrow(&raw const global_proxy),
        0,
        Local_Data::new_String_(ToApiHandle_String_(DirectHandle_Object::new_String__DirectHandle_String_(
            cons_string,
        ))),
    );
    Object::SetInternalField(
        Local_Object::op_arrow(&raw const global),
        0,
        Local_Data::new_String_(ToApiHandle_String_(DirectHandle_Object::new_String__DirectHandle_String_(
            cons_string,
        ))),
    );
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global_node = GetGlobalObject(snapshot, true);
    let string_node =
        GetProperty(isolate, global_node, crate::include::v8_profiler::HeapGraphEdge::kInternal, c"0".as_ptr());
    rt::check!(!string_node.is_null(), V8_Fatal, c"string_node");
    let _cmp =
        base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kConsString, HeapGraphNode::GetType(string_node));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kConsString == string_node->GetType()");
    let first_node =
        GetProperty(isolate, string_node, crate::include::v8_profiler::HeapGraphEdge::kInternal, c"first".as_ptr());
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kString, HeapGraphNode::GetType(first_node));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kString == first_node->GetType()");
    let second_node =
        GetProperty(isolate, string_node, crate::include::v8_profiler::HeapGraphEdge::kInternal, c"second".as_ptr());
    let _cmp =
        base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kString, HeapGraphNode::GetType(second_node));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kString == second_node->GetType()");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
}

pub static register_test_HeapSnapshotConsString: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotConsString() {
    CcTest::ctor(
        register_test_HeapSnapshotConsString.p(),
        Some(TestHeapSnapshotConsString),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotConsString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotConsString.p());
}

pub unsafe fn TestHeapSnapshotSymbol() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"a = Symbol('mySymbol');\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let a = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a.is_null(), V8_Fatal, c"a");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::GetType(a), HeapGraphNode::kSymbol);
    rt::check!(_cmp, V8_Fatal, c"a->GetType() == v8::HeapGraphNode::kSymbol");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"symbol".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(a))
        )),
        V8_Fatal,
        c"v8_str(\"symbol\")->Equals(env.local(), a->GetName()).FromJust()"
    );
    let name = GetProperty(
        LocalContext::isolate(&raw const env),
        a,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"name".as_ptr(),
    );
    rt::check!(!name.is_null(), V8_Fatal, c"name");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"mySymbol".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(name))
        )),
        V8_Fatal,
        c"v8_str(\"mySymbol\")->Equals(env.local(), name->GetName()).FromJust()"
    );
}

pub static register_test_HeapSnapshotSymbol: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotSymbol() {
    CcTest::ctor(
        register_test_HeapSnapshotSymbol.p(),
        Some(TestHeapSnapshotSymbol),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotSymbol".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotSymbol.p());
}

pub unsafe fn TestHeapSnapshotWeakCollection() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"k = {}; v = {}; s = 'str';\nws = new WeakSet(); ws.add(k); ws.add(v); ws[s] = s;\nwm = new WeakMap(); wm.set(k, v); wm[s] = s;\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let k = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"k".as_ptr(),
    );
    rt::check!(!k.is_null(), V8_Fatal, c"k");
    let v = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"v".as_ptr(),
    );
    rt::check!(!v.is_null(), V8_Fatal, c"v");
    let s = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"s".as_ptr(),
    );
    rt::check!(!s.is_null(), V8_Fatal, c"s");
    let ws = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"ws".as_ptr(),
    );
    rt::check!(!ws.is_null(), V8_Fatal, c"ws");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(ws));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == ws->GetType()");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"WeakSet".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(ws))
        )),
        V8_Fatal,
        c"v8_str(\"WeakSet\")->Equals(env.local(), ws->GetName()).FromJust()"
    );
    let ws_table = GetProperty(
        LocalContext::isolate(&raw const env),
        ws,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"table".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kArray, HeapGraphNode::GetType(ws_table));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kArray == ws_table->GetType()");
    let _cmp = CmpEQImpl_i32_i32(3, HeapGraphNode::GetChildrenCount(ws_table));
    rt::check!(_cmp, V8_Fatal, c"3 == ws_table->GetChildrenCount()");
    // Verify that WeakSet table has NO edges to k and v.
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(ws_table);
    while i < count {
        let prop = HeapGraphNode::GetChild(ws_table, i);
        let _cmp = CmpNEImpl_u32_u32(
            HeapGraphNode::GetId(k),
            HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop)),
        );
        rt::check!(_cmp, V8_Fatal, c"k->GetId() != prop->GetToNode()->GetId()");
        i = i.wrapping_add(1);
    }
    let edge_k = FindEphemeronEdge(LocalContext::isolate(&raw const env), ws_table, k);
    let edge_v = FindEphemeronEdge(LocalContext::isolate(&raw const env), ws_table, v);
    rt::check!(!edge_k.is_null(), V8_Fatal, c"(edge_k) != nullptr");
    rt::check!(!edge_v.is_null(), V8_Fatal, c"(edge_v) != nullptr");
    let _cmp = CmpEQImpl_u32_u32(
        HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(edge_k)),
        HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(edge_v)),
    );
    rt::check!(_cmp, V8_Fatal, c"edge_k->GetToNode()->GetId() == edge_v->GetToNode()->GetId()");
    let ws_s = GetProperty(
        LocalContext::isolate(&raw const env),
        ws,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"str".as_ptr(),
    );
    rt::check!(!ws_s.is_null(), V8_Fatal, c"ws_s");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(s), HeapGraphNode::GetId(ws_s));
    rt::check!(_cmp, V8_Fatal, c"s->GetId() == ws_s->GetId()");
    let wm = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"wm".as_ptr(),
    );
    rt::check!(!wm.is_null(), V8_Fatal, c"wm");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(wm));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == wm->GetType()");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"WeakMap".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(wm))
        )),
        V8_Fatal,
        c"v8_str(\"WeakMap\")->Equals(env.local(), wm->GetName()).FromJust()"
    );
    let wm_table = GetProperty(
        LocalContext::isolate(&raw const env),
        wm,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"table".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kArray, HeapGraphNode::GetType(wm_table));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kArray == wm_table->GetType()");
    let _cmp = CmpGTImpl_i32_i32(HeapGraphNode::GetChildrenCount(wm_table), 0);
    rt::check!(_cmp, V8_Fatal, c"wm_table->GetChildrenCount() > 0");
    let mut wm_ephemeron_edges_to_v: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(wm_table);
    while i < count {
        let prop = HeapGraphNode::GetChild(wm_table, i);
        let _cmp = CmpNEImpl_u32_u32(
            HeapGraphNode::GetId(k),
            HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop)),
        );
        rt::check!(_cmp, V8_Fatal, c"k->GetId() != prop->GetToNode()->GetId()");
        if HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop)) == HeapGraphNode::GetId(v)
        {
            let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_250f3(
                crate::include::v8_profiler::HeapGraphEdge::kInternal,
                crate::include::v8_profiler::HeapGraphEdge::GetType(prop),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphEdge::kInternal == prop->GetType()");
            let mut prop_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut prop_name,
                LocalContext::isolate(&raw const env),
                crate::include::v8_profiler::HeapGraphEdge::GetName(prop),
            );
            let _prop_name = rt::guard(&raw mut prop_name);
            rt::check!(
                !strstr_i8_ptr_i8_ptr_f5909(
                    String__Utf8Value::op_deref(&raw mut prop_name),
                    c"pair in WeakMap".as_ptr()
                )
                .is_null(),
                V8_Fatal,
                c"(strstr(*prop_name, \"pair in WeakMap\")) != nullptr"
            );
            wm_ephemeron_edges_to_v = wm_ephemeron_edges_to_v.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(1, wm_ephemeron_edges_to_v);
    rt::check!(_cmp, V8_Fatal, c"1 == wm_ephemeron_edges_to_v");
    // Verify that k has an ephemeron edge to v.
    let mut k_ephemeron_edges_to_v: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(k);
    while i < count {
        let prop = HeapGraphNode::GetChild(k, i);
        if HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop)) == HeapGraphNode::GetId(v)
        {
            let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_250f3(
                crate::include::v8_profiler::HeapGraphEdge::kInternal,
                crate::include::v8_profiler::HeapGraphEdge::GetType(prop),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphEdge::kInternal == prop->GetType()");
            let mut prop_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut prop_name,
                LocalContext::isolate(&raw const env),
                crate::include::v8_profiler::HeapGraphEdge::GetName(prop),
            );
            let _prop_name_2 = rt::guard(&raw mut prop_name);
            rt::check!(
                !strstr_i8_ptr_i8_ptr_f5909(
                    String__Utf8Value::op_deref(&raw mut prop_name),
                    c"pair in WeakMap".as_ptr()
                )
                .is_null(),
                V8_Fatal,
                c"(strstr(*prop_name, \"pair in WeakMap\")) != nullptr"
            );
            k_ephemeron_edges_to_v = k_ephemeron_edges_to_v.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(1, k_ephemeron_edges_to_v);
    rt::check!(_cmp, V8_Fatal, c"1 == k_ephemeron_edges_to_v");
    let wm_s = GetProperty(
        LocalContext::isolate(&raw const env),
        wm,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"str".as_ptr(),
    );
    rt::check!(!wm_s.is_null(), V8_Fatal, c"wm_s");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(s), HeapGraphNode::GetId(wm_s));
    rt::check!(_cmp, V8_Fatal, c"s->GetId() == wm_s->GetId()");
}

pub static register_test_HeapSnapshotWeakCollection: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotWeakCollection() {
    CcTest::ctor(
        register_test_HeapSnapshotWeakCollection.p(),
        Some(TestHeapSnapshotWeakCollection),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotWeakCollection".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotWeakCollection.p());
}

pub unsafe fn TestHeapSnapshotCollection() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"k = {}; v = {}; s = 'str';\nset = new Set(); set.add(k); set.add(v); set[s] = s;\nmap = new Map(); map.set(k, v); map[s] = s;\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let k = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"k".as_ptr(),
    );
    rt::check!(!k.is_null(), V8_Fatal, c"k");
    let v = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"v".as_ptr(),
    );
    rt::check!(!v.is_null(), V8_Fatal, c"v");
    let s = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"s".as_ptr(),
    );
    rt::check!(!s.is_null(), V8_Fatal, c"s");
    let set = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"set".as_ptr(),
    );
    rt::check!(!set.is_null(), V8_Fatal, c"set");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(set));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == set->GetType()");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"Set".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(set))
        )),
        V8_Fatal,
        c"v8_str(\"Set\")->Equals(env.local(), set->GetName()).FromJust()"
    );
    let set_table = GetProperty(
        LocalContext::isolate(&raw const env),
        set,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"table".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kArray, HeapGraphNode::GetType(set_table));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kArray == set_table->GetType()");
    let _cmp = CmpGTImpl_i32_i32(HeapGraphNode::GetChildrenCount(set_table), 0);
    rt::check!(_cmp, V8_Fatal, c"set_table->GetChildrenCount() > 0");
    let mut entries: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(set_table);
    while i < count {
        let prop = HeapGraphNode::GetChild(set_table, i);
        let to_node_id = HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop));
        if to_node_id == HeapGraphNode::GetId(k) || to_node_id == HeapGraphNode::GetId(v) {
            entries = entries.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(2, entries);
    rt::check!(_cmp, V8_Fatal, c"2 == entries");
    let set_s = GetProperty(
        LocalContext::isolate(&raw const env),
        set,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"str".as_ptr(),
    );
    rt::check!(!set_s.is_null(), V8_Fatal, c"set_s");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(s), HeapGraphNode::GetId(set_s));
    rt::check!(_cmp, V8_Fatal, c"s->GetId() == set_s->GetId()");
    let map = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"map".as_ptr(),
    );
    rt::check!(!map.is_null(), V8_Fatal, c"map");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(map));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == map->GetType()");
    rt::check!(
        Maybe_bool::FromJust(&mut Value::Equals(
            Local_String_::op_arrow(&v8_str(c"Map".as_ptr())) as *const Value,
            LocalContext::local(&raw const env),
            Local_Value::new_String_(HeapGraphNode::GetName(map))
        )),
        V8_Fatal,
        c"v8_str(\"Map\")->Equals(env.local(), map->GetName()).FromJust()"
    );
    let map_table = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"table".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kArray, HeapGraphNode::GetType(map_table));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kArray == map_table->GetType()");
    let _cmp = CmpGTImpl_i32_i32(HeapGraphNode::GetChildrenCount(map_table), 0);
    rt::check!(_cmp, V8_Fatal, c"map_table->GetChildrenCount() > 0");
    entries = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(map_table);
    while i < count {
        let prop = HeapGraphNode::GetChild(map_table, i);
        let to_node_id = HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop));
        if to_node_id == HeapGraphNode::GetId(k) || to_node_id == HeapGraphNode::GetId(v) {
            entries = entries.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(2, entries);
    rt::check!(_cmp, V8_Fatal, c"2 == entries");
    let map_s = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"str".as_ptr(),
    );
    rt::check!(!map_s.is_null(), V8_Fatal, c"map_s");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(s), HeapGraphNode::GetId(map_s));
    rt::check!(_cmp, V8_Fatal, c"s->GetId() == map_s->GetId()");
}

pub static register_test_HeapSnapshotCollection: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotCollection() {
    CcTest::ctor(
        register_test_HeapSnapshotCollection.p(),
        Some(TestHeapSnapshotCollection),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotCollection".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotCollection.p());
}

pub static deferred_module_dependency: rt::Global<Global_Module> = rt::Global::zeroed();

pub unsafe fn start_deferred_module_dependency() { rt::at_exit(deferred_module_dependency.p()); }

pub unsafe fn DeferredModuleResolveCallback(
    context: Local_Context,
    specifier: Local_String_,
    import_attributes: Local_FixedArray,
    referrer: Local_Module,
) -> MaybeLocal_Module {
    MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
        deferred_module_dependency.p() as *const PersistentBase_Module,
        CcTest::isolate(),
    ))
}

pub unsafe fn DeferredModuleResolveCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
    DeferredModuleResolveCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn CompileModuleForSnapshot(isolate: *mut Isolate, name: *const i8, source: *const i8) -> Local_Module {
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        Local_Value::new_String_(v8_str(name)),
        0,
        0,
        false,
        -1,
        Local_Value::new(),
        false,
        false,
        true,
        Local_Data::new(),
    );
    let mut compiler_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        v8_str(source),
        &raw const origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _compiler_source = rt::guard(&raw mut compiler_source);
    MaybeLocal_Module::ToLocalChecked(&mut ScriptCompiler::CompileModule(
        isolate,
        &raw mut compiler_source,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    ))
}

// Evaluates a module whose imports all resolve to deferred_module_dependency.
pub unsafe fn EvaluateModuleForSnapshot(context: Local_Context, name: *const i8, source: *const i8) {
    let module = CompileModuleForSnapshot(CcTest::isolate(), name, source);
    rt::check!(
        Maybe_bool::ToChecked(&Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
            Local_Module::op_arrow(&raw const module),
            context,
            Some(DeferredModuleResolveCallback_plain),
            None
        )),
        V8_Fatal,
        c"module->InstantiateModule(context, DeferredModuleResolveCallback) .ToChecked()"
    );
    MaybeLocal_Promise::ToLocalChecked(&mut Module::Evaluate(Local_Module::op_arrow(&raw const module), context));
}

// Returns whether |to| can be reached from |from| by following at most |depth|
// edges.
pub unsafe fn IsReachable(from: *const HeapGraphNode, to: *const HeapGraphNode, depth: i32) -> bool {
    if HeapGraphNode::GetId(from) == HeapGraphNode::GetId(to) {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(from);
    while i < count {
        if IsReachable(
            crate::include::v8_profiler::HeapGraphEdge::GetToNode(HeapGraphNode::GetChild(from, i)),
            to,
            depth.wrapping_sub(1),
        ) {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn TestHeapSnapshotDeferredModuleNamespace() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).js_defer_import_eval, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(&raw const env);
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    PersistentBase_Module::Reset_Module(
        deferred_module_dependency.p() as *mut PersistentBase_Module,
        isolate,
        &CompileModuleForSnapshot(
            isolate,
            c"dependency".as_ptr(),
            c"globalThis.evaluated = true;\nexport const foo = {};\nglobalThis.foo = foo;".as_ptr(),
        ),
    );
    EvaluateModuleForSnapshot(
        context,
        c"deferred-importer".as_ptr(),
        c"import defer * as ns from 'dependency';\nglobalThis.ns = ns;".as_ptr(),
    );
    let mut snapshot = std::ptr::null::<HeapSnapshot>();
    {
        // Evaluating the deferred module while taking the snapshot would be fatal.
        let mut no_js = rt::room!(Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            &raw mut no_js,
            isolate,
            Isolate_DisallowJavascriptExecutionScope::CRASH_ON_FAILURE,
        );
        let _no_js = rt::guard(&raw mut no_js);
        snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    }
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    rt::check!(
        Value::IsUndefined(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
                context,
                Local_Value::new_String_(v8_str(c"evaluated".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"env->Global() ->Get(context, v8_str(\"evaluated\")) .ToLocalChecked() ->IsUndefined()"
    );
    let mut global = GetGlobalObject(snapshot, true);
    let mut ns = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"ns".as_ptr());
    rt::check!(!ns.is_null(), V8_Fatal, c"(ns) != nullptr");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(ns));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == ns->GetType()");
    let _cmp = CmpEQImpl_string_view_ref_string_view_ref(
        string_view { __data_: c"Deferred Module".as_ptr(), __size_: 15 },
        string_view::__Cr_new_i8_ptr_1bb49(GetName_HeapGraphNode_ptr(ns)),
    );
    rt::check!(_cmp, V8_Fatal, c"std::string_view{\"Deferred Module\"} == std::string_view{GetName(ns)}");
    let mut module = GetChildByName(ns, c"system / SourceTextModule".as_ptr());
    rt::check!(!module.is_null(), V8_Fatal, c"(module) != nullptr");
    rt::check!(IsReachable(module, ns, 2), V8_Fatal, c"IsReachable(module, ns, 2)");
    // Evaluate the module, and import it eagerly as well.
    CompileRun(c"ns.foo".as_ptr());
    EvaluateModuleForSnapshot(
        context,
        c"eager-importer".as_ptr(),
        c"import * as eager from 'dependency';\nglobalThis.eager = eager;".as_ptr(),
    );
    rt::check!(
        Value::IsTrue(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
                context,
                Local_Value::new_String_(v8_str(c"evaluated".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"env->Global() ->Get(context, v8_str(\"evaluated\")) .ToLocalChecked() ->IsTrue()"
    );
    snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    global = GetGlobalObject(snapshot, true);
    ns = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"ns".as_ptr());
    rt::check!(!ns.is_null(), V8_Fatal, c"(ns) != nullptr");
    let _cmp = CmpEQImpl_string_view_ref_string_view_ref(
        string_view { __data_: c"Deferred Module".as_ptr(), __size_: 15 },
        string_view::__Cr_new_i8_ptr_1bb49(GetName_HeapGraphNode_ptr(ns)),
    );
    rt::check!(_cmp, V8_Fatal, c"std::string_view{\"Deferred Module\"} == std::string_view{GetName(ns)}");
    let eager = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"eager".as_ptr());
    rt::check!(!eager.is_null(), V8_Fatal, c"(eager) != nullptr");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kObject, HeapGraphNode::GetType(eager));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kObject == eager->GetType()");
    let _cmp = CmpEQImpl_string_view_ref_string_view_ref(
        string_view { __data_: c"Module".as_ptr(), __size_: 6 },
        string_view::__Cr_new_i8_ptr_1bb49(GetName_HeapGraphNode_ptr(eager)),
    );
    rt::check!(_cmp, V8_Fatal, c"std::string_view{\"Module\"} == std::string_view{GetName(eager)}");
    let _cmp = CmpNEImpl_u32_u32(HeapGraphNode::GetId(ns), HeapGraphNode::GetId(eager));
    rt::check!(_cmp, V8_Fatal, c"ns->GetId() != eager->GetId()");
    // Both namespaces reference the same module, which references both of them.
    module = GetChildByName(ns, c"system / SourceTextModule".as_ptr());
    rt::check!(!module.is_null(), V8_Fatal, c"(module) != nullptr");
    let eager_module = GetChildByName(eager, c"system / SourceTextModule".as_ptr());
    rt::check!(!eager_module.is_null(), V8_Fatal, c"(eager_module) != nullptr");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(module), HeapGraphNode::GetId(eager_module));
    rt::check!(_cmp, V8_Fatal, c"module->GetId() == eager_module->GetId()");
    rt::check!(IsReachable(module, ns, 2), V8_Fatal, c"IsReachable(module, ns, 2)");
    rt::check!(IsReachable(module, eager, 2), V8_Fatal, c"IsReachable(module, eager, 2)");
    // The module references the value of its export through the export's Cell.
    let foo = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"foo".as_ptr());
    rt::check!(!foo.is_null(), V8_Fatal, c"(foo) != nullptr");
    rt::check!(IsReachable(module, foo, 3), V8_Fatal, c"IsReachable(module, foo, 3)");
    PersistentBase_Module::Reset(deferred_module_dependency.p() as *mut PersistentBase_Module);
}

pub static register_test_HeapSnapshotDeferredModuleNamespace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotDeferredModuleNamespace() {
    CcTest::ctor(
        register_test_HeapSnapshotDeferredModuleNamespace.p(),
        Some(TestHeapSnapshotDeferredModuleNamespace),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotDeferredModuleNamespace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotDeferredModuleNamespace.p());
}

pub unsafe fn TestHeapSnapshotMap() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function Z() { this.foo = {}; this.bar = 0; }\nz = new Z();\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let z = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"z".as_ptr(),
    );
    rt::check!(!z.is_null(), V8_Fatal, c"z");
    let map = GetProperty(
        LocalContext::isolate(&raw const env),
        z,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"map".as_ptr(),
    );
    rt::check!(!map.is_null(), V8_Fatal, c"map");
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            map,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"map".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"map\")"
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            map,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"prototype".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"prototype\")"
    );
    let parent_map = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"back_pointer".as_ptr(),
    );
    rt::check!(!parent_map.is_null(), V8_Fatal, c"parent_map");
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            map,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"back_pointer".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"back_pointer\")"
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            map,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"descriptors".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"descriptors\")"
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            parent_map,
            crate::include::v8_profiler::HeapGraphEdge::kWeak,
            c"transition".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), parent_map, v8::HeapGraphEdge::kWeak, \"transition\")"
    );
}

pub static register_test_HeapSnapshotMap: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotMap() {
    CcTest::ctor(
        register_test_HeapSnapshotMap.p(),
        Some(TestHeapSnapshotMap),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotMap.p());
}

pub unsafe fn TestHeapSnapshotInternalReferences() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const global_template), 2);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        global_template,
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let global_proxy = Context::Global(LocalContext::op_arrow(&raw mut env));
    let global = GetHiddenPrototype(isolate, global_proxy);
    let _cmp = CmpEQImpl_i32_i32(2, Object::InternalFieldCount(Local_Object::op_arrow(&raw const global)));
    rt::check!(_cmp, V8_Fatal, c"2 == global->InternalFieldCount()");
    let obj = Object::New(isolate);
    Object::SetInternalField(Local_Object::op_arrow(&raw const global), 0, Local_Data::new_Number(v8_num(17.0)));
    Object::SetInternalField(Local_Object::op_arrow(&raw const global), 1, Local_Data::new_Object(obj));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global_node = GetGlobalObject(snapshot, true);
    rt::check!(
        GetProperty(
            LocalContext::isolate(&raw const env),
            global_node,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"0".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"!GetProperty(env.isolate(), global_node, v8::HeapGraphEdge::kInternal, \"0\")"
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            global_node,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"1".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), global_node, v8::HeapGraphEdge::kInternal, \"1\")"
    );
}

pub static register_test_HeapSnapshotInternalReferences: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotInternalReferences() {
    CcTest::ctor(
        register_test_HeapSnapshotInternalReferences.p(),
        Some(TestHeapSnapshotInternalReferences),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotInternalReferences".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotInternalReferences.p());
}

pub unsafe fn TestHeapSnapshotEphemeron() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"class KeyClass{};\nclass ValueClass{};\nvar wm = new WeakMap();\nfunction foo(key) { wm.set(key, new ValueClass()); }\nvar key = new KeyClass();\nfoo(key);".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let key = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"key".as_ptr(),
    );
    rt::check!(!key.is_null(), V8_Fatal, c"key");
    let weakmap = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"wm".as_ptr(),
    );
    rt::check!(!weakmap.is_null(), V8_Fatal, c"weakmap");
    let weakmap_table = GetProperty(
        LocalContext::isolate(&raw const env),
        weakmap,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"table".as_ptr(),
    );
    rt::check!(!weakmap_table.is_null(), V8_Fatal, c"weakmap_table");
    let mut success: bool = false;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(key);
    while i < count {
        let edge = HeapGraphNode::GetChild(key, i);
        let child = crate::include::v8_profiler::HeapGraphEdge::GetToNode(edge);
        if strcmp(c"ValueClass".as_ptr(), GetName_HeapGraphNode_ptr(child)) == 0 {
            let mut edge_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut edge_name,
                CcTest::isolate(),
                crate::include::v8_profiler::HeapGraphEdge::GetName(edge),
            );
            let _edge_name = rt::guard(&raw mut edge_name);
            rt::large!(end_of_label, stringstream);
            stringstream::ctor(end_of_label);
            let _end_of_label = rt::guard(end_of_label);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (end_of_label as *mut u8).add(16) as *mut ostream,
                                        c"/ part of key (KeyClass @".as_ptr(),
                                    ),
                                    HeapGraphNode::GetId(key),
                                ),
                                c") -> value (ValueClass @".as_ptr(),
                            ),
                            HeapGraphNode::GetId(child),
                        ),
                        c") pair in WeakMap (table @".as_ptr(),
                    ),
                    HeapGraphNode::GetId(weakmap_table),
                ),
                c")".as_ptr(),
            );
            rt::check!(
                !{
                    rt::temp!(t_1, string);
                    !EndsWith(
                        String__Utf8Value::op_deref(&raw mut edge_name),
                        string::c_str({
                            stringstream::str__const(t_1.p(), end_of_label);
                            t_1.live()
                        }),
                    )
                },
                V8_Fatal,
                c"EndsWith(*edge_name, end_of_label.str().c_str())"
            );
            success = true;
            break;
        }
        i = i.wrapping_add(1);
    }
    rt::check!(success, V8_Fatal, c"success");
}

pub static register_test_HeapSnapshotEphemeron: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotEphemeron() {
    CcTest::ctor(
        register_test_HeapSnapshotEphemeron.p(),
        Some(TestHeapSnapshotEphemeron),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotEphemeron".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotEphemeron.p());
}

pub unsafe fn TestHeapSnapshotAddressReuse() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function A() {}\nvar a = [];\nfor (var i = 0; i < 10000; ++i)\n  a[i] = new A();\n".as_ptr());
    let snapshot1 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot1, 3), V8_Fatal, c"ValidateSnapshot(snapshot1)");
    let maxId1 = HeapSnapshot::GetMaxSnapshotJSObjectId(snapshot1);
    CompileRun(c"for (var i = 0; i < 10000; ++i)\n  a[i] = new A();\n".as_ptr());
    InvokeMajorGC(CcTest::heap());
    let snapshot2 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot2, 3), V8_Fatal, c"ValidateSnapshot(snapshot2)");
    let global2 = GetGlobalObject(snapshot2, true);
    let array_node = GetProperty(
        LocalContext::isolate(&raw const env),
        global2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!array_node.is_null(), V8_Fatal, c"array_node");
    let mut wrong_count: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(array_node);
    while i < count {
        'next: {
            let prop = HeapGraphNode::GetChild(array_node, i);
            if crate::include::v8_profiler::HeapGraphEdge::GetType(prop) as i32
                != crate::include::v8_profiler::HeapGraphEdge::kElement as i32
            {
                break 'next;
            }
            let id = HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop));
            if id < maxId1 {
                wrong_count = wrong_count.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(0, wrong_count);
    rt::check!(_cmp, V8_Fatal, c"0 == wrong_count");
}

pub static register_test_HeapSnapshotAddressReuse: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotAddressReuse() {
    CcTest::ctor(
        register_test_HeapSnapshotAddressReuse.p(),
        Some(TestHeapSnapshotAddressReuse),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotAddressReuse".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotAddressReuse.p());
}

pub unsafe fn TestHeapEntryIdsAndArrayShift() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function AnObject() {\n    this.first = 'first';\n    this.second = 'second';\n}\nvar a = new Array();\nfor (var i = 0; i < 10; ++i)\n  a.push(new AnObject());\n".as_ptr());
    let snapshot1 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot1, 3), V8_Fatal, c"ValidateSnapshot(snapshot1)");
    CompileRun(c"for (var i = 0; i < 1; ++i)\n  a.shift();\n".as_ptr());
    InvokeMajorGC(CcTest::heap());
    let snapshot2 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot2, 3), V8_Fatal, c"ValidateSnapshot(snapshot2)");
    let global1 = GetGlobalObject(snapshot1, true);
    let global2 = GetGlobalObject(snapshot2, true);
    let _cmp = CmpNEImpl_u32_u32(0, HeapGraphNode::GetId(global1));
    rt::check!(_cmp, V8_Fatal, c"0u != global1->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(global1), HeapGraphNode::GetId(global2));
    rt::check!(_cmp, V8_Fatal, c"global1->GetId() == global2->GetId()");
    let a1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a1.is_null(), V8_Fatal, c"a1");
    let k1 = GetProperty(
        LocalContext::isolate(&raw const env),
        a1,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"elements".as_ptr(),
    );
    rt::check!(!k1.is_null(), V8_Fatal, c"k1");
    let a2 = GetProperty(
        LocalContext::isolate(&raw const env),
        global2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a2.is_null(), V8_Fatal, c"a2");
    let k2 = GetProperty(
        LocalContext::isolate(&raw const env),
        a2,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"elements".as_ptr(),
    );
    rt::check!(!k2.is_null(), V8_Fatal, c"k2");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(a1), HeapGraphNode::GetId(a2));
    rt::check!(_cmp, V8_Fatal, c"a1->GetId() == a2->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(k1), HeapGraphNode::GetId(k2));
    rt::check!(_cmp, V8_Fatal, c"k1->GetId() == k2->GetId()");
}

pub static register_test_HeapEntryIdsAndArrayShift: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapEntryIdsAndArrayShift() {
    CcTest::ctor(
        register_test_HeapEntryIdsAndArrayShift.p(),
        Some(TestHeapEntryIdsAndArrayShift),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapEntryIdsAndArrayShift".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapEntryIdsAndArrayShift.p());
}

pub unsafe fn TestHeapEntryIdsAndGC() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function A() {}\nfunction B(x) { this.x = x; }\nvar a = new A();\nvar b = new B(a);".as_ptr());
    let snapshot1 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot1, 3), V8_Fatal, c"ValidateSnapshot(snapshot1)");
    InvokeMajorGC(CcTest::heap());
    let snapshot2 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot2, 3), V8_Fatal, c"ValidateSnapshot(snapshot2)");
    let _cmp = CmpGTImpl_u32_u32(HeapSnapshot::GetMaxSnapshotJSObjectId(snapshot1), 7000);
    rt::check!(_cmp, V8_Fatal, c"snapshot1->GetMaxSnapshotJSObjectId() > 7000u");
    rt::check!(
        HeapSnapshot::GetMaxSnapshotJSObjectId(snapshot1) <= HeapSnapshot::GetMaxSnapshotJSObjectId(snapshot2),
        V8_Fatal,
        c"snapshot1->GetMaxSnapshotJSObjectId() <= snapshot2->GetMaxSnapshotJSObjectId()"
    );
    let global1 = GetGlobalObject(snapshot1, true);
    let global2 = GetGlobalObject(snapshot2, true);
    let _cmp = CmpNEImpl_u32_u32(0, HeapGraphNode::GetId(global1));
    rt::check!(_cmp, V8_Fatal, c"0u != global1->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(global1), HeapGraphNode::GetId(global2));
    rt::check!(_cmp, V8_Fatal, c"global1->GetId() == global2->GetId()");
    let A1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"A".as_ptr(),
    );
    rt::check!(!A1.is_null(), V8_Fatal, c"A1");
    let A2 = GetProperty(
        LocalContext::isolate(&raw const env),
        global2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"A".as_ptr(),
    );
    rt::check!(!A2.is_null(), V8_Fatal, c"A2");
    let _cmp = CmpNEImpl_u32_u32(0, HeapGraphNode::GetId(A1));
    rt::check!(_cmp, V8_Fatal, c"0u != A1->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(A1), HeapGraphNode::GetId(A2));
    rt::check!(_cmp, V8_Fatal, c"A1->GetId() == A2->GetId()");
    let B1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"B".as_ptr(),
    );
    rt::check!(!B1.is_null(), V8_Fatal, c"B1");
    let B2 = GetProperty(
        LocalContext::isolate(&raw const env),
        global2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"B".as_ptr(),
    );
    rt::check!(!B2.is_null(), V8_Fatal, c"B2");
    let _cmp = CmpNEImpl_u32_u32(0, HeapGraphNode::GetId(B1));
    rt::check!(_cmp, V8_Fatal, c"0u != B1->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(B1), HeapGraphNode::GetId(B2));
    rt::check!(_cmp, V8_Fatal, c"B1->GetId() == B2->GetId()");
    let a1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a1.is_null(), V8_Fatal, c"a1");
    let a2 = GetProperty(
        LocalContext::isolate(&raw const env),
        global2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(!a2.is_null(), V8_Fatal, c"a2");
    let _cmp = CmpNEImpl_u32_u32(0, HeapGraphNode::GetId(a1));
    rt::check!(_cmp, V8_Fatal, c"0u != a1->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(a1), HeapGraphNode::GetId(a2));
    rt::check!(_cmp, V8_Fatal, c"a1->GetId() == a2->GetId()");
    let b1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"b".as_ptr(),
    );
    rt::check!(!b1.is_null(), V8_Fatal, c"b1");
    let b2 = GetProperty(
        LocalContext::isolate(&raw const env),
        global2,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"b".as_ptr(),
    );
    rt::check!(!b2.is_null(), V8_Fatal, c"b2");
    let _cmp = CmpNEImpl_u32_u32(0, HeapGraphNode::GetId(b1));
    rt::check!(_cmp, V8_Fatal, c"0u != b1->GetId()");
    let _cmp = CmpEQImpl_u32_u32(HeapGraphNode::GetId(b1), HeapGraphNode::GetId(b2));
    rt::check!(_cmp, V8_Fatal, c"b1->GetId() == b2->GetId()");
}

pub static register_test_HeapEntryIdsAndGC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapEntryIdsAndGC() {
    CcTest::ctor(
        register_test_HeapEntryIdsAndGC.p(),
        Some(TestHeapEntryIdsAndGC),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapEntryIdsAndGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapEntryIdsAndGC.p());
}

pub unsafe fn TestHeapSnapshotJSONSerialization() {
    let isolate = CcTest::isolate();
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    CompileRun(c"function A(s) { this.s = s; }\nfunction B(x) { this.x = x; }\nvar a = new A(\"String \\n\\r\\u0008\\u0081\\u0101\\u0801\\u8001\");\nvar b = new B(a);".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let mut stream = TestJSONStream::new();
    let _stream = rt::guard(&raw mut stream);
    HeapSnapshot::Serialize(snapshot, &raw mut stream as *mut OutputStream, HeapSnapshot::kJSON);
    let _cmp = CmpGTImpl_i32_i32(TestJSONStream::size(&raw mut stream), 0);
    rt::check!(_cmp, V8_Fatal, c"stream.size() > 0");
    let _cmp = CmpEQImpl_i32_i32(1, TestJSONStream::eos_signaled(&raw mut stream));
    rt::check!(_cmp, V8_Fatal, c"1 == stream.eos_signaled()");
    let mut json = rt::room!(UniqueArray_i8);
    UniqueArray_i8::NewForOverwrite(&raw mut json, TestJSONStream::size(&raw mut stream) as usize);
    let _json = rt::guard(&raw mut json);
    TestJSONStream::WriteTo(
        &raw mut stream,
        Vector_i8::new_i8_18446744073709551615(UniqueArray_i8::as_span(&raw const json)),
    );
    // Verify that snapshot string is valid JSON.
    let json_res: *mut OneByteResource = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
        OneByteResource::new(Vector_i8::new_i8_18446744073709551615(UniqueArray_i8::as_span(&raw const json))),
    );
    let json_string = MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
        LocalContext::isolate(&raw const env),
        json_res as *mut String__ExternalOneByteStringResource,
    ));
    let context = Context::New(
        LocalContext::isolate(&raw const env),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal_ObjectTemplate::new(),
        MaybeLocal_Value::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let snapshot_parse_result =
        MaybeLocal_Value::ToLocalChecked(&mut JSON::Parse(context, json_string, optional_ScriptOrigin::new(nullopt)));
    rt::check!(
        Value::IsObject(Local_Value::op_arrow(&raw const snapshot_parse_result)),
        V8_Fatal,
        c"snapshot_parse_result->IsObject()"
    );
    // Verify that snapshot object has required fields.
    let parsed_snapshot: Local_Object = snapshot_parse_result.As_Object();
    rt::check!(
        Value::IsObject(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const parsed_snapshot),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"snapshot".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"parsed_snapshot->Get(env.local(), v8_str(\"snapshot\")) .ToLocalChecked() ->IsObject()"
    );
    rt::check!(
        Value::IsArray(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const parsed_snapshot),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"nodes".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"parsed_snapshot->Get(env.local(), v8_str(\"nodes\")) .ToLocalChecked() ->IsArray()"
    );
    rt::check!(
        Value::IsArray(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const parsed_snapshot),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"edges".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"parsed_snapshot->Get(env.local(), v8_str(\"edges\")) .ToLocalChecked() ->IsArray()"
    );
    rt::check!(
        Value::IsArray(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const parsed_snapshot),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"locations".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"parsed_snapshot->Get(env.local(), v8_str(\"locations\")) .ToLocalChecked() ->IsArray()"
    );
    rt::check!(
        Value::IsArray(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const parsed_snapshot),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"strings".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"parsed_snapshot->Get(env.local(), v8_str(\"strings\")) .ToLocalChecked() ->IsArray()"
    );
    // Get node and edge "member" offsets.
    Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"parsed".as_ptr())),
        Local_Value::new_Object(parsed_snapshot),
    ));
    let meta_analysis_result = CompileRun(c"var meta = parsed.snapshot.meta;\nvar edge_count_offset = meta.node_fields.indexOf('edge_count');\nvar node_fields_count = meta.node_fields.length;\nvar edge_fields_count = meta.edge_fields.length;\nvar edge_type_offset = meta.edge_fields.indexOf('type');\nvar edge_name_offset = meta.edge_fields.indexOf('name_or_index');\nvar edge_to_node_offset = meta.edge_fields.indexOf('to_node');\nvar property_type =    meta.edge_types[edge_type_offset].indexOf('property');\nvar shortcut_type =    meta.edge_types[edge_type_offset].indexOf('shortcut');\nvar internal_type =    meta.edge_types[edge_type_offset].indexOf('internal');\nvar node_count = parsed.nodes.length / node_fields_count;\nvar first_edge_indexes = parsed.first_edge_indexes = [];\nfor (var i = 0, first_edge_index = 0; i < node_count; ++i) {\n  first_edge_indexes[i] = first_edge_index;\n  first_edge_index += edge_fields_count *\n      parsed.nodes[i * node_fields_count + edge_count_offset];\n}\nfirst_edge_indexes[node_count] = first_edge_index;\n".as_ptr());
    rt::check!(!meta_analysis_result.base.base.IsEmpty(), V8_Fatal, c"!meta_analysis_result.IsEmpty()");
    // A helper function for processing encoded nodes.
    CompileRun(c"function GetChildPosByProperty(pos, prop_name, prop_type) {\n  if (typeof(pos) != 'number') {\n    throw new Error('Pos must be a number: ' + pos);\n  }\n  var nodes = parsed.nodes;\n  var edges = parsed.edges;\n  var strings = parsed.strings;\n  var node_ordinal = pos / node_fields_count;\n  for (var i = parsed.first_edge_indexes[node_ordinal],\n      count = parsed.first_edge_indexes[node_ordinal + 1];\n      i < count; i += edge_fields_count) {\n    if (edges[i + edge_type_offset] === prop_type\n        && strings[edges[i + edge_name_offset]] === prop_name)\n      return edges[i + edge_to_node_offset];\n  }\n  var prop_type_name = meta.edge_types[edge_type_offset][prop_type];\n  throw new Error('Child property \"' + prop_name + '\" with type \"' +                  prop_type_name + '\" not found');\n}\n".as_ptr());
    // Get the string index using the path:
    //   <root> -> <native_context>.<global_object>.b.x.s
    let string_obj_pos_val = CompileRun(c"var name_offset = meta.node_fields.indexOf('name');\nvar native_context_pos = -1;\nfor (var i = 0; i < parsed.nodes.length; i += node_fields_count) {\n  var name = parsed.strings[parsed.nodes[i + name_offset]];\n  if (name && name.indexOf('system / NativeContext') === 0) {\n    native_context_pos = i;\n    break;\n  }\n}\nGetChildPosByProperty(\n  GetChildPosByProperty(\n    GetChildPosByProperty(      GetChildPosByProperty(        native_context_pos,        \"global_object\", internal_type),\n      \"b\", property_type),\n    \"x\", property_type),  \"s\", property_type)".as_ptr());
    rt::check!(!string_obj_pos_val.base.base.IsEmpty(), V8_Fatal, c"!string_obj_pos_val.IsEmpty()");
    let string_obj_pos: i32 = rt::f64_to_i32(Number::Value(Local_Number::op_arrow(
        &MaybeLocal_Number::ToLocalChecked(&mut Value::ToNumber(
            Local_Value::op_arrow(&raw const string_obj_pos_val),
            LocalContext::local(&raw const env),
        )),
    )));
    let nodes_array = MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
        Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const parsed_snapshot),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"nodes".as_ptr())),
        ))),
        LocalContext::local(&raw const env),
    ));
    let string_index: i32 = rt::f64_to_i32(Number::Value(Local_Number::op_arrow(&MaybeLocal_Number::ToLocalChecked(
        &mut Value::ToNumber(
            Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
                Local_Object::op_arrow(&raw const nodes_array),
                LocalContext::local(&raw const env),
                string_obj_pos.wrapping_add(1) as u32,
            ))),
            LocalContext::local(&raw const env),
        ),
    ))));
    let _cmp = CmpGTImpl_i32_i32(string_index, 0);
    rt::check!(_cmp, V8_Fatal, c"string_index > 0");
    let strings_array = MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
        Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const parsed_snapshot),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"strings".as_ptr())),
        ))),
        LocalContext::local(&raw const env),
    ));
    let string = MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
        Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
            Local_Object::op_arrow(&raw const strings_array),
            LocalContext::local(&raw const env),
            string_index as u32,
        ))),
        LocalContext::local(&raw const env),
    ));
    let ref_string = MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
        Local_Value::op_arrow(&CompileRun(c"\"String \\n\\r\\u0008\\u0081\\u0101\\u0801\\u8001\"".as_ptr())),
        LocalContext::local(&raw const env),
    ));
    let _cmp: bool = {
        rt::temp!(t_3, String__Utf8Value);
        rt::temp!(t_2, string);
        rt::temp!(t_5, String__Utf8Value);
        rt::temp!(t_4, string);
        string::ctor_0(
            t_2.p(),
            String__Utf8Value::op_deref({
                String__Utf8Value::ctor(
                    t_3.p(),
                    LocalContext::isolate(&raw const env),
                    Local_Value::new_String_(ref_string),
                );
                t_3.live()
            }),
            rt::zeroed!(allocator_i8),
        );
        CmpEQImpl_string_ref_string_ref(t_2.live(), {
            string::ctor_0(
                t_4.p(),
                String__Utf8Value::op_deref({
                    String__Utf8Value::ctor(
                        t_5.p(),
                        LocalContext::isolate(&raw const env),
                        Local_Value::new_String_(string),
                    );
                    t_5.live()
                }),
                rt::zeroed!(allocator_i8),
            );
            t_4.live()
        })
    };
    rt::check!(_cmp, V8_Fatal, c"std::string(*v8::String::Utf8Value(env.isolate(), ref_string)) == std::string(*v8::String::Utf8Value(env.isolate(), string))");
}

pub static register_test_HeapSnapshotJSONSerialization: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotJSONSerialization() {
    CcTest::ctor(
        register_test_HeapSnapshotJSONSerialization.p(),
        Some(TestHeapSnapshotJSONSerialization),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotJSONSerialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotJSONSerialization.p());
}

pub unsafe fn TestHeapSnapshotJSONSerializationAborting() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let mut stream = TestJSONStream::new_i32(5);
    let _stream = rt::guard(&raw mut stream);
    HeapSnapshot::Serialize(snapshot, &raw mut stream as *mut OutputStream, HeapSnapshot::kJSON);
    let _cmp = CmpGTImpl_i32_i32(TestJSONStream::size(&raw mut stream), 0);
    rt::check!(_cmp, V8_Fatal, c"stream.size() > 0");
    let _cmp = CmpEQImpl_i32_i32(0, TestJSONStream::eos_signaled(&raw mut stream));
    rt::check!(_cmp, V8_Fatal, c"0 == stream.eos_signaled()");
}

pub static register_test_HeapSnapshotJSONSerializationAborting: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotJSONSerializationAborting() {
    CcTest::ctor(
        register_test_HeapSnapshotJSONSerializationAborting.p(),
        Some(TestHeapSnapshotJSONSerializationAborting),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotJSONSerializationAborting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotJSONSerializationAborting.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestStatsStream {
    pub base: OutputStream,
    pub eos_signaled_: i32,
    pub updates_written_: i32,
    pub entries_count_: u32,
    pub entries_size_: u32,
    pub intervals_count_: i32,
    pub first_interval_index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestStatsStream_vtable {
    pub destroy: unsafe fn(*mut TestStatsStream),
    pub delete: unsafe fn(*mut TestStatsStream),
    pub EndOfStream: unsafe fn(*mut TestStatsStream),
    pub GetChunkSize: unsafe fn(*mut TestStatsStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut TestStatsStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk: unsafe fn(*mut TestStatsStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

impl rt::Destroy for TestStatsStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestStatsStream) { TestStatsStream::dtor(this) }
}

pub static TestStatsStream_VTABLE: rt::Const<(rt::VTable<TestStatsStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestStatsStream_vtable {
        destroy: TestStatsStream::dtor,
        delete: |p0| unsafe {
            TestStatsStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EndOfStream: TestStatsStream::EndOfStream,
        GetChunkSize: |p0| unsafe { OutputStream::GetChunkSize(p0 as *mut OutputStream) },
        WriteAsciiChunk: TestStatsStream::WriteAsciiChunk,
        WriteHeapStatsChunk: TestStatsStream::WriteHeapStatsChunk,
    },
},));

impl TestStatsStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            eos_signaled_: 0,
            updates_written_: 0,
            entries_count_: 0,
            entries_size_: 0,
            intervals_count_: 0,
            first_interval_index_: -1,
        };
        this.base.vptr = &raw const TestStatsStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OutputStream::dtor(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn EndOfStream(this: *mut Self) { (*this).eos_signaled_ = (*this).eos_signaled_.wrapping_add(1); }

    #[inline]
    pub unsafe fn WriteAsciiChunk(this: *mut Self, buffer: *mut i8, chars_written: i32) -> OutputStream_WriteResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn WriteHeapStatsChunk(
        this: *mut Self,
        buffer: *mut HeapStatsUpdate,
        updates_written: i32,
    ) -> OutputStream_WriteResult {
        (*this).intervals_count_ = (*this).intervals_count_.wrapping_add(1);
        rt::check!(updates_written != 0, V8_Fatal, c"updates_written");
        (*this).updates_written_ = (*this).updates_written_.wrapping_add(updates_written);
        (*this).entries_count_ = 0;
        if (*this).first_interval_index_ == -1 && updates_written != 0 {
            (*this).first_interval_index_ = (*buffer.add(0)).index as i32;
        }
        for i in 0..updates_written {
            (*this).entries_count_ = (*this).entries_count_.wrapping_add((*buffer.offset(i as isize)).count);
            (*this).entries_size_ = (*this).entries_size_.wrapping_add((*buffer.offset(i as isize)).size);
        }
        OutputStream::kContinue
    }

    #[inline]
    pub unsafe fn eos_signaled(this: *mut Self) -> i32 { (*this).eos_signaled_ }

    #[inline]
    pub unsafe fn updates_written(this: *mut Self) -> i32 { (*this).updates_written_ }

    #[inline]
    pub unsafe fn entries_count(this: *const Self) -> u32 { (*this).entries_count_ }

    #[inline]
    pub unsafe fn entries_size(this: *const Self) -> u32 { (*this).entries_size_ }

    #[inline]
    pub unsafe fn intervals_count(this: *const Self) -> i32 { (*this).intervals_count_ }

    #[inline]
    pub unsafe fn first_interval_index(this: *const Self) -> i32 { (*this).first_interval_index_ }
}

pub unsafe fn GetHeapStatsUpdate(ret: *mut TestStatsStream, heap_profiler: *mut HeapProfiler, object_id: *mut u32) {
    *ret = TestStatsStream::new();
    let mut timestamp: isize = -1;
    let last_seen_id = HeapProfiler::GetHeapStats(heap_profiler, ret as *mut OutputStream, &raw mut timestamp);
    if !object_id.is_null() {
        *object_id = last_seen_id;
    }
    let _cmp = CmpNEImpl_i32_isize(-1, timestamp);
    rt::check!(_cmp, V8_Fatal, c"-1 != timestamp");
    let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::eos_signaled(ret));
    rt::check!(_cmp, V8_Fatal, c"1 == stream.eos_signaled()");
}

pub unsafe fn TestHeapSnapshotObjectsStats() {
    // Concurrent allocation and conservative stack scanning might break results.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
    let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, CcTest::heap());
    let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, false);
    // We have to call GC 6 times. In other case the garbage will be
    // the reason of flakiness.
    for _ in 0..6i32 {
        InvokeMajorGC(CcTest::heap());
    }
    let mut initial_id: u32 = 0;
    {
        // Single chunk of data expected in update. Initial data.
        let mut stats_update = rt::room!(TestStatsStream);
        GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, &raw mut initial_id);
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
        let _cmp = CmpLTImpl_u32_u32(0, TestStatsStream::entries_size(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"0u < stats_update.entries_size()");
        let _cmp = CmpEQImpl_i32_i32(0, TestStatsStream::first_interval_index(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"0 == stats_update.first_interval_index()");
    }
    // No data expected in update because nothing has happened.
    let mut same_id: u32 = 0;
    let _cmp: bool = {
        rt::temp!(t_1, TestStatsStream);
        GetHeapStatsUpdate(t_1.p(), heap_profiler, &raw mut same_id);
        CmpEQImpl_i32_i32(0, TestStatsStream::updates_written(t_1.live()))
    };
    rt::check!(_cmp, V8_Fatal, c"0 == GetHeapStatsUpdate(heap_profiler, &same_id).updates_written()");
    let _cmp = CmpEQImpl_u32_u32(initial_id, same_id);
    rt::check!(_cmp, V8_Fatal, c"initial_id == same_id");
    {
        let mut additional_string_id: u32 = 0;
        let _inner_scope_1 = rt::scoped(HandleScope::new(isolate));
        v8_str(c"string1".as_ptr());
        {
            // Single chunk of data with one new entry expected in update.
            let mut stats_update = rt::room!(TestStatsStream);
            GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, &raw mut additional_string_id);
            let _cmp = CmpLTImpl_u32_u32(same_id, additional_string_id);
            rt::check!(_cmp, V8_Fatal, c"same_id < additional_string_id");
            let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
            let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
            rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
            let _cmp = CmpLTImpl_u32_u32(0, TestStatsStream::entries_size(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"0u < stats_update.entries_size()");
            let _cmp = CmpEQImpl_u32_u32(1, TestStatsStream::entries_count(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"1u == stats_update.entries_count()");
            let _cmp = CmpEQImpl_i32_i32(2, TestStatsStream::first_interval_index(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"2 == stats_update.first_interval_index()");
        }
        // No data expected in update because nothing happened.
        let mut last_id: u32 = 0;
        let _cmp: bool = {
            rt::temp!(t_2, TestStatsStream);
            GetHeapStatsUpdate(t_2.p(), heap_profiler, &raw mut last_id);
            CmpEQImpl_i32_i32(0, TestStatsStream::updates_written(t_2.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"0 == GetHeapStatsUpdate(heap_profiler, &last_id).updates_written()");
        let _cmp = CmpEQImpl_u32_u32(additional_string_id, last_id);
        rt::check!(_cmp, V8_Fatal, c"additional_string_id == last_id");
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(isolate));
            v8_str(c"string2".as_ptr());
            let mut entries_size: u32 = 0;
            {
                let _inner_scope_3 = rt::scoped(HandleScope::new(isolate));
                v8_str(c"string3".as_ptr());
                v8_str(c"string4".as_ptr());
                {
                    // Single chunk of data with three new entries expected in update.
                    let mut stats_update = rt::room!(TestStatsStream);
                    GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, std::ptr::null_mut::<u32>());
                    let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
                    rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
                    let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
                    rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
                    entries_size = TestStatsStream::entries_size(&raw const stats_update);
                    let _cmp = CmpLTImpl_u32_u32(0, entries_size);
                    rt::check!(_cmp, V8_Fatal, c"0u < entries_size = stats_update.entries_size()");
                    let _cmp = CmpEQImpl_u32_u32(3, TestStatsStream::entries_count(&raw const stats_update));
                    rt::check!(_cmp, V8_Fatal, c"3u == stats_update.entries_count()");
                    let _cmp = CmpEQImpl_i32_i32(4, TestStatsStream::first_interval_index(&raw const stats_update));
                    rt::check!(_cmp, V8_Fatal, c"4 == stats_update.first_interval_index()");
                }
            }
            {
                // Single chunk of data with two left entries expected in update.
                let mut stats_update = rt::room!(TestStatsStream);
                GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, std::ptr::null_mut::<u32>());
                let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
                rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
                let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
                rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
                let _cmp = CmpGTImpl_u32_u32(entries_size, TestStatsStream::entries_size(&raw const stats_update));
                rt::check!(_cmp, V8_Fatal, c"entries_size > stats_update.entries_size()");
                let _cmp = CmpEQImpl_u32_u32(1, TestStatsStream::entries_count(&raw const stats_update));
                rt::check!(_cmp, V8_Fatal, c"1u == stats_update.entries_count()");
                let _cmp = CmpEQImpl_i32_i32(4, TestStatsStream::first_interval_index(&raw const stats_update));
                rt::check!(_cmp, V8_Fatal, c"4 == stats_update.first_interval_index()");
            }
        }
        {
            // Single chunk of data with 0 left entries expected in update.
            let mut stats_update = rt::room!(TestStatsStream);
            GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, std::ptr::null_mut::<u32>());
            let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
            let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
            rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
            let _cmp = CmpEQImpl_u32_u32(0, TestStatsStream::entries_size(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"0u == stats_update.entries_size()");
            let _cmp = CmpEQImpl_u32_u32(0, TestStatsStream::entries_count(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"0u == stats_update.entries_count()");
            let _cmp = CmpEQImpl_i32_i32(4, TestStatsStream::first_interval_index(&raw const stats_update));
            rt::check!(_cmp, V8_Fatal, c"4 == stats_update.first_interval_index()");
        }
    }
    {
        // Single chunk of data with 0 left entries expected in update.
        let mut stats_update = rt::room!(TestStatsStream);
        GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, std::ptr::null_mut::<u32>());
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
        let _cmp = CmpEQImpl_u32_u32(0, TestStatsStream::entries_size(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"0u == stats_update.entries_size()");
        let _cmp = CmpEQImpl_u32_u32(0, TestStatsStream::entries_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"0u == stats_update.entries_count()");
        let _cmp = CmpEQImpl_i32_i32(2, TestStatsStream::first_interval_index(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"2 == stats_update.first_interval_index()");
    }
    // With conservative stack scanning disabled and with direct locals, a
    // v8::Local<v8::Array> here would be reclaimed by GetHeapStatsUpdate.
    let mut array = Persistent_Array::new_Array(isolate, Array::New(isolate, 0));
    let _array = rt::guard(&raw mut array);
    let _cmp = CmpEQImpl_u32_u32(
        0,
        Array::Length(Local_Array::op_arrow(&PersistentBase_Array::Get(&raw const array.base, isolate))),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == array.Get(isolate)->Length()");
    // Force array's buffer allocation.
    Maybe_bool::FromJust(&mut Object::Set(
        Local_Array::op_arrow(&PersistentBase_Array::Get(&raw const array.base, isolate)) as *mut Object,
        LocalContext::local(&raw const env),
        2,
        Local_Value::new_Number(v8_num(7.0)),
    ));
    let mut entries_size: u32 = 0;
    {
        // Single chunk of data with 2 entries expected in update.
        let mut stats_update = rt::room!(TestStatsStream);
        GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, std::ptr::null_mut::<u32>());
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::updates_written(&raw mut stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.updates_written()");
        entries_size = TestStatsStream::entries_size(&raw const stats_update);
        let _cmp = CmpLTImpl_u32_u32(0, entries_size);
        rt::check!(_cmp, V8_Fatal, c"0u < entries_size = stats_update.entries_size()");
        let _cmp = CmpEQImpl_u32_u32(2, TestStatsStream::entries_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"2u == stats_update.entries_count()");
        let _cmp = CmpEQImpl_i32_i32(8, TestStatsStream::first_interval_index(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"8 == stats_update.first_interval_index()");
    }
    for i in 0..100i32 {
        Maybe_bool::FromJust(&mut Object::Set(
            Local_Array::op_arrow(&PersistentBase_Array::Get(&raw const array.base, isolate)) as *mut Object,
            LocalContext::local(&raw const env),
            i as u32,
            Local_Value::new_Number(v8_num(i as f64)),
        ));
    }
    {
        // Single chunk of data with 1 entry expected in update.
        let mut stats_update = rt::room!(TestStatsStream);
        GetHeapStatsUpdate(&raw mut stats_update, heap_profiler, std::ptr::null_mut::<u32>());
        let _cmp = CmpEQImpl_i32_i32(1, TestStatsStream::intervals_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"1 == stats_update.intervals_count()");
        let _cmp = CmpEQImpl_i32_i32(2, TestStatsStream::updates_written(&raw mut stats_update));
        rt::check!(_cmp, V8_Fatal, c"2 == stats_update.updates_written()");
        let _cmp = CmpLTImpl_u32_u32(entries_size, TestStatsStream::entries_size(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"entries_size < stats_update.entries_size()");
        let _cmp = CmpEQImpl_u32_u32(2, TestStatsStream::entries_count(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"2u == stats_update.entries_count()");
        let _cmp = CmpEQImpl_i32_i32(8, TestStatsStream::first_interval_index(&raw const stats_update));
        rt::check!(_cmp, V8_Fatal, c"8 == stats_update.first_interval_index()");
    }
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_HeapSnapshotObjectsStats: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotObjectsStats() {
    CcTest::ctor(
        register_test_HeapSnapshotObjectsStats.p(),
        Some(TestHeapSnapshotObjectsStats),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotObjectsStats".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotObjectsStats.p());
}

pub unsafe fn TestHeapObjectIds() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let kLength: i32 = 10;
    let mut objects: [Local_Object; 10] = {
        rt::large!(v_1, [Local_Object; 10]);
        rt::construct_array(v_1 as *mut Local_Object, 10usize, |e_2| *e_2 = Local_Object::new());
        *v_1
    };
    rt::large!(ids, [u32; 10]);
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, false);
    for i in 0..kLength {
        *(&raw mut objects as *mut Local_Object).offset(i as isize) = Object::New(isolate);
    }
    {
        rt::temp!(t_3, TestStatsStream);
        GetHeapStatsUpdate(t_3.p(), heap_profiler, std::ptr::null_mut::<u32>());
        t_3.live()
    };
    for i in 0..kLength {
        let id = HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_Object(*(&raw mut objects as *mut Local_Object).offset(i as isize)),
        );
        let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, id);
        rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != id");
        *(ids as *mut u32).offset(i as isize) = id;
    }
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
    InvokeMemoryReducingMajorGCs(CcTest::heap());
    for i in 0..kLength {
        let id = HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_Object(*(&raw mut objects as *mut Local_Object).offset(i as isize)),
        );
        let _cmp = CmpEQImpl_u32_u32(*(ids as *mut u32).offset(i as isize), id);
        rt::check!(_cmp, V8_Fatal, c"ids[i] == id");
        let obj = HeapProfiler::FindObjectById(heap_profiler, *(ids as *mut u32).offset(i as isize));
        rt::check!(
            Maybe_bool::FromJust(&mut Value::Equals(
                Local_Object::op_arrow((&raw mut objects as *mut Local_Object).offset(i as isize)) as *const Value,
                LocalContext::local(&raw const env),
                obj
            )),
            V8_Fatal,
            c"objects[i]->Equals(env.local(), obj).FromJust()"
        );
    }
    HeapProfiler::ClearObjectIds(heap_profiler);
    for i in 0..kLength {
        let id = HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_Object(*(&raw mut objects as *mut Local_Object).offset(i as isize)),
        );
        let _cmp = CmpEQImpl_u32_u32(HeapProfiler::kUnknownObjectId, id);
        rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId == id");
        let obj = HeapProfiler::FindObjectById(heap_profiler, *(ids as *mut u32).offset(i as isize));
        rt::check!(obj.base.base.IsEmpty(), V8_Fatal, c"obj.IsEmpty()");
    }
}

pub static register_test_HeapObjectIds: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapObjectIds() {
    CcTest::ctor(
        register_test_HeapObjectIds.p(),
        Some(TestHeapObjectIds),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapObjectIds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapObjectIds.p());
}

pub unsafe fn CheckChildrenIds(snapshot: *const HeapSnapshot, node: *const HeapGraphNode, level_: i32, max_level: i32) {
    if level_ > max_level {
        return;
    }
    let _cmp = CmpEQImpl_4d6a(node, HeapSnapshot::GetNodeById(snapshot, HeapGraphNode::GetId(node)));
    rt::check!(_cmp, V8_Fatal, c"node == snapshot->GetNodeById(node->GetId())");
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(node);
    while i < count {
        let prop = HeapGraphNode::GetChild(node, i);
        let child = HeapSnapshot::GetNodeById(
            snapshot,
            HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop)),
        );
        let _cmp = CmpEQImpl_u32_u32(
            HeapGraphNode::GetId(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop)),
            HeapGraphNode::GetId(child),
        );
        rt::check!(_cmp, V8_Fatal, c"prop->GetToNode()->GetId() == child->GetId()");
        let _cmp = CmpEQImpl_4d6a(crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop), child);
        rt::check!(_cmp, V8_Fatal, c"prop->GetToNode() == child");
        CheckChildrenIds(snapshot, child, level_.wrapping_add(1), max_level);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn TestHeapSnapshotGetNodeById() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let root = HeapSnapshot::GetRoot(snapshot);
    CheckChildrenIds(snapshot, root, 0, 3);
    rt::check!(
        HeapSnapshot::GetNodeById(snapshot, 0x1000000).is_null(),
        V8_Fatal,
        c"!snapshot->GetNodeById(0x1000000UL)"
    );
}

pub static register_test_HeapSnapshotGetNodeById: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotGetNodeById() {
    CcTest::ctor(
        register_test_HeapSnapshotGetNodeById.p(),
        Some(TestHeapSnapshotGetNodeById),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotGetNodeById".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotGetNodeById.p());
}

pub unsafe fn TestHeapSnapshotGetSnapshotObjectId() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"globalObject = {};\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let global_object = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"globalObject".as_ptr(),
    );
    rt::check!(!global_object.is_null(), V8_Fatal, c"global_object");
    let globalObjectHandle = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"globalObject".as_ptr())),
    ));
    rt::check!(!globalObjectHandle.base.base.IsEmpty(), V8_Fatal, c"!globalObjectHandle.IsEmpty()");
    rt::check!(
        Value::IsObject(Local_Value::op_arrow(&raw const globalObjectHandle)),
        V8_Fatal,
        c"globalObjectHandle->IsObject()"
    );
    let id = HeapProfiler::GetObjectId_Local_Value(heap_profiler, globalObjectHandle);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != id");
    let _cmp = CmpEQImpl_u32_u32(id, HeapGraphNode::GetId(global_object));
    rt::check!(_cmp, V8_Fatal, c"id == global_object->GetId()");
}

pub static register_test_HeapSnapshotGetSnapshotObjectId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotGetSnapshotObjectId() {
    CcTest::ctor(
        register_test_HeapSnapshotGetSnapshotObjectId.p(),
        Some(TestHeapSnapshotGetSnapshotObjectId),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotGetSnapshotObjectId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotGetSnapshotObjectId.p());
}

pub unsafe fn TestHeapSnapshotUnknownSnapshotObjectId() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"globalObject = {};\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let node = HeapSnapshot::GetNodeById(snapshot, HeapProfiler::kUnknownObjectId);
    rt::check!(node.is_null(), V8_Fatal, c"!node");
}

pub static register_test_HeapSnapshotUnknownSnapshotObjectId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotUnknownSnapshotObjectId() {
    CcTest::ctor(
        register_test_HeapSnapshotUnknownSnapshotObjectId.p(),
        Some(TestHeapSnapshotUnknownSnapshotObjectId),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotUnknownSnapshotObjectId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotUnknownSnapshotObjectId.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestActivityControl {
    pub base: ActivityControl,
    pub done_: i32,
    pub total_: i32,
    pub abort_count_: i32,
    pub reported_finish_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestActivityControl_vtable {
    pub destroy: unsafe fn(*mut TestActivityControl),
    pub delete: unsafe fn(*mut TestActivityControl),
    pub ReportProgressValue: unsafe fn(*mut TestActivityControl, u32, u32) -> ActivityControl_ControlOption,
}

pub static TestActivityControl_VTABLE: rt::Const<(rt::VTable<TestActivityControl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestActivityControl_vtable {
            destroy: TestActivityControl::dtor,
            delete: |p0| unsafe {
                TestActivityControl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportProgressValue: TestActivityControl::ReportProgressValue,
        },
    },));

impl TestActivityControl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ActivityControl::dtor(this as *mut ActivityControl); }

    #[inline]
    pub unsafe fn new(abort_count: i32) -> Self {
        let mut this = Self {
            base: ActivityControl::new(),
            done_: 0,
            total_: 0,
            abort_count_: abort_count,
            reported_finish_: false,
        };
        this.base.vptr = &raw const TestActivityControl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ReportProgressValue(this: *mut Self, done: u32, total: u32) -> ActivityControl_ControlOption {
        (*this).done_ = done as i32;
        (*this).total_ = total as i32;
        let _cmp = CmpLEImpl_i32_i32((*this).done_, (*this).total_);
        rt::check!(_cmp, V8_Fatal, c"done_ <= total_");
        if (*this).done_ == (*this).total_ {
            rt::check!(!(*this).reported_finish_, V8_Fatal, c"!reported_finish_");
            (*this).reported_finish_ = true;
        }
        (*this).abort_count_ = (*this).abort_count_.wrapping_sub(1);
        if (*this).abort_count_ != 0 { ActivityControl::kContinue } else { ActivityControl::kAbort }
    }

    #[inline]
    pub unsafe fn done(this: *mut Self) -> i32 { (*this).done_ }

    #[inline]
    pub unsafe fn total(this: *mut Self) -> i32 { (*this).total_ }
}

pub unsafe fn TestTakeHeapSnapshotAborting() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let snapshots_count = HeapProfiler::GetSnapshotCount(heap_profiler);
    let mut aborting_control = TestActivityControl::new(1);
    let no_snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        &raw mut aborting_control as *mut ActivityControl,
        std::ptr::null_mut::<HeapProfiler_ContextNameResolver>(),
        true,
        false,
    );
    rt::check!(no_snapshot.is_null(), V8_Fatal, c"!no_snapshot");
    let _cmp = CmpEQImpl_i32_i32(snapshots_count, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"snapshots_count == heap_profiler->GetSnapshotCount()");
    let _cmp = CmpGTImpl_i32_i32(
        TestActivityControl::total(&raw mut aborting_control),
        TestActivityControl::done(&raw mut aborting_control),
    );
    rt::check!(_cmp, V8_Fatal, c"aborting_control.total() > aborting_control.done()");
    let mut control = TestActivityControl::new(-1);
    let snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        &raw mut control as *mut ActivityControl,
        std::ptr::null_mut::<HeapProfiler_ContextNameResolver>(),
        true,
        false,
    );
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    rt::check!(!snapshot.is_null(), V8_Fatal, c"snapshot");
    let _cmp = CmpEQImpl_i32_i32(snapshots_count.wrapping_add(1), HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"snapshots_count + 1 == heap_profiler->GetSnapshotCount()");
    let _cmp =
        CmpEQImpl_i32_i32(TestActivityControl::total(&raw mut control), TestActivityControl::done(&raw mut control));
    rt::check!(_cmp, V8_Fatal, c"control.total() == control.done()");
    let _cmp = CmpGTImpl_i32_i32(TestActivityControl::total(&raw mut control), 0);
    rt::check!(_cmp, V8_Fatal, c"control.total() > 0");
}

pub static register_test_TakeHeapSnapshotAborting: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TakeHeapSnapshotAborting() {
    CcTest::ctor(
        register_test_TakeHeapSnapshotAborting.p(),
        Some(TestTakeHeapSnapshotAborting),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TakeHeapSnapshotAborting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TakeHeapSnapshotAborting.p());
}

pub unsafe fn TestTakeHeapSnapshotReportFinishOnce() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let mut control = TestActivityControl::new(-1);
    let snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        &raw mut control as *mut ActivityControl,
        std::ptr::null_mut::<HeapProfiler_ContextNameResolver>(),
        true,
        false,
    );
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let _cmp =
        CmpEQImpl_i32_i32(TestActivityControl::total(&raw mut control), TestActivityControl::done(&raw mut control));
    rt::check!(_cmp, V8_Fatal, c"control.total() == control.done()");
    let _cmp = CmpGTImpl_i32_i32(TestActivityControl::total(&raw mut control), 0);
    rt::check!(_cmp, V8_Fatal, c"control.total() > 0");
}

pub static register_test_TakeHeapSnapshotReportFinishOnce: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TakeHeapSnapshotReportFinishOnce() {
    CcTest::ctor(
        register_test_TakeHeapSnapshotReportFinishOnce.p(),
        Some(TestTakeHeapSnapshotReportFinishOnce),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TakeHeapSnapshotReportFinishOnce".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TakeHeapSnapshotReportFinishOnce.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder {
    pub base: PersistentHandleVisitor,
    pub isolate_: *mut Isolate,
    pub graph_: *mut EmbedderGraph,
    pub classid_to_group_: [*mut EmbedderGraph_Node; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilder),
    pub delete: unsafe fn(*mut EmbedderGraphBuilder),
    pub VisitPersistentHandle: unsafe fn(*mut EmbedderGraphBuilder, *mut Persistent_Value, u16),
}

pub static EmbedderGraphBuilder_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphBuilder_vtable {
            destroy: EmbedderGraphBuilder::dtor,
            delete: |p0| unsafe {
                EmbedderGraphBuilder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPersistentHandle: EmbedderGraphBuilder::VisitPersistentHandle,
        },
    },));

impl EmbedderGraphBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PersistentHandleVisitor::dtor(this as *mut PersistentHandleVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder_Node {
    pub base: EmbedderGraph_Node,
    pub name_: *const i8,
    pub size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder_Node_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilder_Node),
    pub delete: unsafe fn(*mut EmbedderGraphBuilder_Node),
    pub Name: unsafe fn(*mut EmbedderGraphBuilder_Node) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderGraphBuilder_Node) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderGraphBuilder_Node) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderGraphBuilder_Node) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderGraphBuilder_Node) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderGraphBuilder_Node) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderGraphBuilder_Node) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderGraphBuilder_Node) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderGraphBuilder_Node) -> *const rt::c_void,
}

pub static EmbedderGraphBuilder_Node_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilder_Node_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphBuilder_Node_vtable {
            destroy: EmbedderGraphBuilder_Node::dtor,
            delete: |p0| unsafe {
                EmbedderGraphBuilder_Node::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Name: EmbedderGraphBuilder_Node::Name,
            SizeInBytes: EmbedderGraphBuilder_Node::SizeInBytes,
            WrapperNode: |p0| unsafe { EmbedderGraph_Node::WrapperNode(p0 as *mut EmbedderGraph_Node) },
            IsRootNode: |p0| unsafe { EmbedderGraph_Node::IsRootNode(p0 as *mut EmbedderGraph_Node) },
            IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
            NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
            GetNativeObject: |p0| unsafe { EmbedderGraph_Node::GetNativeObject(p0 as *mut EmbedderGraph_Node) },
            GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
            GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
        },
    },));

impl EmbedderGraphBuilder_Node {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderGraph_Node::dtor(this as *mut EmbedderGraph_Node); }

    #[inline]
    pub unsafe fn new(name: *const i8, size: usize) -> Self {
        let mut this = Self { base: EmbedderGraph_Node::new(), name_: name, size_: size };
        this.base.vptr = &raw const EmbedderGraphBuilder_Node_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // v8::EmbedderGraph::Node
    #[inline]
    pub unsafe fn Name(this: *mut Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn SizeInBytes(this: *mut Self) -> usize { (*this).size_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder_Group {
    pub base: EmbedderGraphBuilder_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder_Group_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilder_Group),
    pub delete: unsafe fn(*mut EmbedderGraphBuilder_Group),
    pub Name: unsafe fn(*mut EmbedderGraphBuilder_Group) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderGraphBuilder_Group) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderGraphBuilder_Group) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderGraphBuilder_Group) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderGraphBuilder_Group) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderGraphBuilder_Group) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderGraphBuilder_Group) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderGraphBuilder_Group) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderGraphBuilder_Group) -> *const rt::c_void,
}

pub static EmbedderGraphBuilder_Group_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilder_Group_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphBuilder_Group_vtable {
            destroy: EmbedderGraphBuilder_Group::dtor,
            delete: |p0| unsafe {
                EmbedderGraphBuilder_Group::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Name: |p0| unsafe { EmbedderGraphBuilder_Node::Name(p0 as *mut EmbedderGraphBuilder_Node) },
            SizeInBytes: |p0| unsafe { EmbedderGraphBuilder_Node::SizeInBytes(p0 as *mut EmbedderGraphBuilder_Node) },
            WrapperNode: |p0| unsafe { EmbedderGraph_Node::WrapperNode(p0 as *mut EmbedderGraph_Node) },
            IsRootNode: EmbedderGraphBuilder_Group::IsRootNode,
            IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
            NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
            GetNativeObject: |p0| unsafe { EmbedderGraph_Node::GetNativeObject(p0 as *mut EmbedderGraph_Node) },
            GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
            GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
        },
    },));

impl EmbedderGraphBuilder_Group {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderGraphBuilder_Node::dtor(this as *mut EmbedderGraphBuilder_Node); }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self { base: EmbedderGraphBuilder_Node::new(name, 0) };
        this.base.base.vptr = &raw const EmbedderGraphBuilder_Group_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // v8::EmbedderGraph::EmbedderNode
    #[inline]
    pub unsafe fn IsRootNode(this: *mut Self) -> bool { true }
}

impl EmbedderGraphBuilder {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, graph: *mut EmbedderGraph) -> Self {
        let mut this = Self {
            base: PersistentHandleVisitor::new(),
            isolate_: isolate,
            graph_: graph,
            classid_to_group_: rt::room!([*mut EmbedderGraph_Node; 3]),
        };
        this.base.vptr = &raw const EmbedderGraphBuilder_VTABLE.0.0.slots as *const rt::Table;
        this.classid_to_group_[0] = std::ptr::null_mut::<EmbedderGraph_Node>();
        this.classid_to_group_[1] = EmbedderGraphImpl::AddNode(
            graph as *mut EmbedderGraphImpl,
            unique_ptr_Node::new_Group_f6f0(
                &mut rt::scoped(unique_ptr_Group::new_default_delete_Group_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilder_Group>()) as *mut EmbedderGraphBuilder_Group,
                    EmbedderGraphBuilder_Group::new(c"aaa-group".as_ptr()),
                )))
                .0,
            ),
        );
        this.classid_to_group_[2] = EmbedderGraphImpl::AddNode(
            graph as *mut EmbedderGraphImpl,
            unique_ptr_Node::new_Group_f6f0(
                &mut rt::scoped(unique_ptr_Group::new_default_delete_Group_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilder_Group>()) as *mut EmbedderGraphBuilder_Group,
                    EmbedderGraphBuilder_Group::new(c"ccc-group".as_ptr()),
                )))
                .0,
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn BuildEmbedderGraph(isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
        let mut builder = Self::new(isolate, graph);
        GlobalHandles::IterateAllRootsForTesting(
            crate::src::execution::isolate::Isolate::global_handles(
                isolate as *const crate::src::execution::isolate::Isolate,
            ),
            &raw mut builder as *mut PersistentHandleVisitor,
        );
    }

    #[inline]
    pub unsafe fn VisitPersistentHandle(this: *mut Self, value: *mut Persistent_Value, class_id: u16) {
        let wrapper = Local_Value::New_PersistentBase_Value_ref((*this).isolate_, value as *const PersistentBase_Value);
        if class_id == 1 {
            if Value::IsString(Local_Value::op_arrow(&raw const wrapper)) {
                let mut utf8 = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(&raw mut utf8, CcTest::isolate(), wrapper);
                let _utf8 = rt::guard(&raw mut utf8);
                let node: *mut EmbedderGraph_Node = EmbedderGraphImpl::V8Node_Local_Value_ref(
                    (*this).graph_ as *mut EmbedderGraphImpl,
                    &raw const wrapper,
                );
                let group: *mut EmbedderGraph_Node = (*this).classid_to_group_[1];
                EmbedderGraphImpl::AddEdge(
                    (*this).graph_ as *mut EmbedderGraphImpl,
                    node,
                    group,
                    std::ptr::null::<i8>(),
                );
                EmbedderGraphImpl::AddEdge(
                    (*this).graph_ as *mut EmbedderGraphImpl,
                    group,
                    node,
                    std::ptr::null::<i8>(),
                );
            }
        } else if class_id == 2 {
            if Value::IsString(Local_Value::op_arrow(&raw const wrapper)) {
                let mut utf8 = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(&raw mut utf8, CcTest::isolate(), wrapper);
                let _utf8_2 = rt::guard(&raw mut utf8);
                let node: *mut EmbedderGraph_Node = EmbedderGraphImpl::V8Node_Local_Value_ref(
                    (*this).graph_ as *mut EmbedderGraphImpl,
                    &raw const wrapper,
                );
                let group: *mut EmbedderGraph_Node = (*this).classid_to_group_[2];
                EmbedderGraphImpl::AddEdge(
                    (*this).graph_ as *mut EmbedderGraphImpl,
                    node,
                    group,
                    std::ptr::null::<i8>(),
                );
                EmbedderGraphImpl::AddEdge(
                    (*this).graph_ as *mut EmbedderGraphImpl,
                    group,
                    node,
                    std::ptr::null::<i8>(),
                );
            }
        }
    }
}

pub unsafe fn GetNode(
    parent: *const HeapGraphNode,
    type_: HeapGraphNode_Type,
    name: *const i8,
) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(parent);
    while i < count {
        let node = crate::include::v8_profiler::HeapGraphEdge::GetToNode(HeapGraphNode::GetChild(parent, i));
        if HeapGraphNode::GetType(node) as i32 == type_ as i32 && strcmp(name, GetName_HeapGraphNode_ptr(node)) == 0 {
            return node;
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn TestHeapSnapshotRetainedObjectInfo() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(EmbedderGraphBuilder::BuildEmbedderGraph),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let mut p_AAA = Persistent_String_::new_String_(isolate, v8_str(c"AAA".as_ptr()));
    let _p_AAA = rt::guard(&raw mut p_AAA);
    PersistentBase_String_::SetWrapperClassId(&raw mut p_AAA.base, 1);
    let mut p_BBB = Persistent_String_::new_String_(isolate, v8_str(c"BBB".as_ptr()));
    let _p_BBB = rt::guard(&raw mut p_BBB);
    PersistentBase_String_::SetWrapperClassId(&raw mut p_BBB.base, 1);
    let mut p_CCC = Persistent_String_::new_String_(isolate, v8_str(c"CCC".as_ptr()));
    let _p_CCC = rt::guard(&raw mut p_CCC);
    PersistentBase_String_::SetWrapperClassId(&raw mut p_CCC.base, 2);
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let gc_roots = GetNode(HeapSnapshot::GetRoot(snapshot), HeapGraphNode::kSynthetic, c"(GC roots)".as_ptr());
    rt::check!(!gc_roots.is_null(), V8_Fatal, c"(gc_roots) != nullptr");
    let native_group_aaa = GetNode(gc_roots, HeapGraphNode::kSynthetic, c"aaa-group".as_ptr());
    rt::check!(!native_group_aaa.is_null(), V8_Fatal, c"(native_group_aaa) != nullptr");
    let native_group_ccc = GetNode(gc_roots, HeapGraphNode::kSynthetic, c"ccc-group".as_ptr());
    rt::check!(!native_group_ccc.is_null(), V8_Fatal, c"(native_group_ccc) != nullptr");
    let n_AAA = GetNode(native_group_aaa, HeapGraphNode::kString, c"AAA".as_ptr());
    rt::check!(!n_AAA.is_null(), V8_Fatal, c"n_AAA");
    let n_BBB = GetNode(native_group_aaa, HeapGraphNode::kString, c"BBB".as_ptr());
    rt::check!(!n_BBB.is_null(), V8_Fatal, c"n_BBB");
    let n_CCC = GetNode(native_group_ccc, HeapGraphNode::kString, c"CCC".as_ptr());
    rt::check!(!n_CCC.is_null(), V8_Fatal, c"n_CCC");
    let _cmp = CmpEQImpl_4d6a(native_group_aaa, GetChildByName(n_AAA, c"aaa-group".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"native_group_aaa == GetChildByName(n_AAA, \"aaa-group\")");
    let _cmp = CmpEQImpl_4d6a(native_group_aaa, GetChildByName(n_BBB, c"aaa-group".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"native_group_aaa == GetChildByName(n_BBB, \"aaa-group\")");
    let _cmp = CmpEQImpl_4d6a(native_group_ccc, GetChildByName(n_CCC, c"ccc-group".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"native_group_ccc == GetChildByName(n_CCC, \"ccc-group\")");
}

pub static register_test_HeapSnapshotRetainedObjectInfo: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotRetainedObjectInfo() {
    CcTest::ctor(
        register_test_HeapSnapshotRetainedObjectInfo.p(),
        Some(TestHeapSnapshotRetainedObjectInfo),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotRetainedObjectInfo".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotRetainedObjectInfo.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode {
    pub base: EmbedderGraph_Node,
    pub name_: *const i8,
    pub size_: usize,
    pub native_object_: *mut rt::c_void,
    pub wrapper_node_: *mut EmbedderGraph_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode),
    pub delete: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode),
    pub Name: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> usize,
    pub WrapperNode:
        unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> *mut rt::c_void,
    pub GetDetachedness:
        unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) -> *const rt::c_void,
}

pub static EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_VTABLE: rt::Const<(
    rt::VTable<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_vtable {
        destroy: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::dtor,
        delete: |p0| unsafe {
            EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Name: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::Name,
        SizeInBytes: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::SizeInBytes,
        WrapperNode: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::WrapperNode,
        IsRootNode: |p0| unsafe { EmbedderGraph_Node::IsRootNode(p0 as *mut EmbedderGraph_Node) },
        IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
        NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
        GetNativeObject: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::GetNativeObject,
        GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
        GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
    },
},));

impl EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderGraph_Node::dtor(this as *mut EmbedderGraph_Node); }

    #[inline]
    pub unsafe fn new(
        native_object: *mut rt::c_void,
        name: *const i8,
        size: usize,
        wrapper_node: *mut EmbedderGraph_Node,
    ) -> Self {
        let mut this = Self {
            base: EmbedderGraph_Node::new(),
            name_: name,
            size_: size,
            native_object_: native_object,
            wrapper_node_: wrapper_node,
        };
        this.base.vptr =
            &raw const EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // v8::EmbedderGraph::Node
    #[inline]
    pub unsafe fn Name(this: *mut Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn SizeInBytes(this: *mut Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn WrapperNode(this: *mut Self) -> *mut EmbedderGraph_Node { (*this).wrapper_node_ }

    #[inline]
    pub unsafe fn GetNativeObject(this: *mut Self) -> *mut rt::c_void {
        if !(*this).native_object_.is_null() { (*this).native_object_ } else { this as *mut rt::c_void }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode {
    pub base: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode),
    pub delete: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode),
    pub Name: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> *mut rt::c_void,
    pub GetDetachedness:
        unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) -> *const rt::c_void,
}

pub static EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_VTABLE: rt::Const<(
    rt::VTable<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_vtable {
        destroy: EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode::dtor,
        delete: |p0| unsafe {
            EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Name: |p0| unsafe {
            EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::Name(
                p0 as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
            )
        },
        SizeInBytes: |p0| unsafe {
            EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::SizeInBytes(
                p0 as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
            )
        },
        WrapperNode: |p0| unsafe {
            EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::WrapperNode(
                p0 as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
            )
        },
        IsRootNode: EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode::IsRootNode,
        IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
        NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
        GetNativeObject: |p0| unsafe {
            EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::GetNativeObject(
                p0 as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
            )
        },
        GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
        GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
    },
},));

impl EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::dtor(
            this as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
        );
    }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self {
            base: EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::new(
                std::ptr::null_mut::<rt::c_void>(),
                name,
                0,
                std::ptr::null_mut::<EmbedderGraph_Node>(),
            ),
        };
        this.base.base.vptr =
            &raw const EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // v8::EmbedderGraph::EmbedderNode
    #[inline]
    pub unsafe fn IsRootNode(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId_BuildParameter {
    pub wrapper: *mut Persistent_String_,
    pub native1: *mut rt::c_void,
    pub native2: *mut rt::c_void,
}

impl EmbedderGraphBuilderForNativeSnapshotObjectId {
    #[inline]
    pub unsafe fn BuildEmbedderGraph(isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
        let parameter = data as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_BuildParameter;
        let local_str = Local_String_::New_PersistentBase_String__ref(
            isolate,
            (*parameter).wrapper as *const PersistentBase_String_,
        );
        let v8_node: *mut EmbedderGraph_Node =
            EmbedderGraphImpl::V8Node_Local_Value_ref(graph as *mut EmbedderGraphImpl, &local_str.As_Value());
        rt::check!(
            !((**(v8_node as *const *const EmbedderGraph_Node_vtable)).IsEmbedderNode)(v8_node),
            V8_Fatal,
            c"!v8_node->IsEmbedderNode()"
        );
        let root_node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
            graph as *mut EmbedderGraphImpl,
            unique_ptr_Node::new_RootNode_fdd3(
                &mut rt::scoped(unique_ptr_RootNode::new_default_delete_RootNode_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode>())
                        as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode,
                    EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode::new(c"root".as_ptr()),
                )))
                .0,
            ),
        );
        let non_merged_node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
            graph as *mut EmbedderGraphImpl,
            unique_ptr_Node::new_RegularNode_cfff(
                &mut rt::scoped(unique_ptr_RegularNode::new_default_delete_RegularNode_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode>())
                        as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
                    EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::new(
                        (*parameter).native1,
                        c"non-merged".as_ptr(),
                        0,
                        std::ptr::null_mut::<EmbedderGraph_Node>(),
                    ),
                )))
                .0,
            ),
        );
        let merged_node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
            graph as *mut EmbedderGraphImpl,
            unique_ptr_Node::new_RegularNode_cfff(
                &mut rt::scoped(unique_ptr_RegularNode::new_default_delete_RegularNode_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode>())
                        as *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
                    EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode::new(
                        (*parameter).native2,
                        c"merged".as_ptr(),
                        0,
                        v8_node,
                    ),
                )))
                .0,
            ),
        );
        EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, root_node, non_merged_node, std::ptr::null::<i8>());
        EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, root_node, merged_node, std::ptr::null::<i8>());
    }
}

pub unsafe fn TestNativeSnapshotObjectId() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let mut wrapper = Persistent_String_::new_String_(isolate, v8_str(c"wrapper".as_ptr()));
    let _wrapper = rt::guard(&raw mut wrapper);
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut parameter = EmbedderGraphBuilderForNativeSnapshotObjectId_BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::BuildEmbedderGraph),
        &raw mut parameter as *mut rt::c_void,
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let non_merged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native1 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, non_merged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    let merged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, merged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    let _cmp = CmpNEImpl_u32_u32(non_merged_id, merged_id);
    rt::check!(_cmp, V8_Fatal, c"non_merged_id != merged_id");
    let non_merged_node = HeapSnapshot::GetNodeById(snapshot, non_merged_id);
    rt::check!(!non_merged_node.is_null(), V8_Fatal, c"(non_merged_node) != nullptr");
    let merged_node = HeapSnapshot::GetNodeById(snapshot, merged_id);
    rt::check!(!merged_node.is_null(), V8_Fatal, c"(merged_node) != nullptr");
    HeapProfiler::ClearObjectIds(heap_profiler);
    let _cmp = CmpEQImpl_u32_u32(
        HeapProfiler::kUnknownObjectId,
        HeapProfiler::GetObjectId(heap_profiler, &raw mut native1 as *mut rt::c_void),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native1)");
    let _cmp = CmpEQImpl_u32_u32(
        HeapProfiler::kUnknownObjectId,
        HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native2)");
}

pub static register_test_NativeSnapshotObjectId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeSnapshotObjectId() {
    CcTest::ctor(
        register_test_NativeSnapshotObjectId.p(),
        Some(TestNativeSnapshotObjectId),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NativeSnapshotObjectId.p());
}

pub unsafe fn TestNativeSnapshotObjectIdMoving() {
    // Required to allow moving specific objects.
    let mut manual_gc_scope = rt::room!(ManualGCScope);
    ManualGCScope::ctor(&raw mut manual_gc_scope, *CcTest_isolate_.p() as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
    // Concurrent allocation writes page flags in a racy way.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    let mut wrapper = Persistent_String_::new_String_(isolate, v8_str(c"wrapper".as_ptr()));
    let _wrapper = rt::guard(&raw mut wrapper);
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut parameter = EmbedderGraphBuilderForNativeSnapshotObjectId_BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::BuildEmbedderGraph),
        &raw mut parameter as *mut rt::c_void,
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let mut non_merged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native1 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, non_merged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    let mut merged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, merged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    let _cmp = CmpNEImpl_u32_u32(non_merged_id, merged_id);
    rt::check!(_cmp, V8_Fatal, c"non_merged_id != merged_id");
    let non_merged_node = HeapSnapshot::GetNodeById(snapshot, non_merged_id);
    rt::check!(!non_merged_node.is_null(), V8_Fatal, c"(non_merged_node) != nullptr");
    let merged_node = HeapSnapshot::GetNodeById(snapshot, merged_id);
    rt::check!(!merged_node.is_null(), V8_Fatal, c"(merged_node) != nullptr");
    {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let local = Local_String_::New_PersistentBase_String__ref(isolate, &raw const wrapper.base);
        let internal = Cast_String__String__DirectHandle(
            Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&Local_String_::Cast_String_(local)), false),
            SourceLocation::CurrentIfDebug(),
        );
        ForceEvacuationCandidate(NormalPage::FromHeapObject(internal.op_deref().base));
    }
    InvokeMajorGC(CcTest::heap());
    non_merged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native1 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, non_merged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    merged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, merged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    let _cmp = CmpNEImpl_u32_u32(non_merged_id, merged_id);
    rt::check!(_cmp, V8_Fatal, c"non_merged_id != merged_id");
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_NativeSnapshotObjectIdMoving: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeSnapshotObjectIdMoving() {
    CcTest::ctor(
        register_test_NativeSnapshotObjectIdMoving.p(),
        Some(TestNativeSnapshotObjectIdMoving),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectIdMoving".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NativeSnapshotObjectIdMoving.p());
}

pub unsafe fn TestNativeSnapshotObjectIdReplaced() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let mut wrapper = Persistent_String_::new_String_(isolate, v8_str(c"wrapper".as_ptr()));
    let _wrapper = rt::guard(&raw mut wrapper);
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut replacement: i32 = 0;
    let mut parameter = EmbedderGraphBuilderForNativeSnapshotObjectId_BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    let callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)> =
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::BuildEmbedderGraph);
    HeapProfiler::AddBuildEmbedderGraphCallback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
    rt::check!(
        ValidateSnapshot(HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()), 3),
        V8_Fatal,
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let wrapper_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, wrapper_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != wrapper_id");
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_String_(PersistentBase_String_::Get(&raw const wrapper.base, isolate)),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))");
    rt::check!(
        ValidateSnapshot(HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()), 3),
        V8_Fatal,
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let _cmp =
        CmpEQImpl_u32_u32(wrapper_id, HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void));
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(&native2)");
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_String_(PersistentBase_String_::Get(&raw const wrapper.base, isolate)),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))");
    parameter.native2 = &raw mut replacement as *mut rt::c_void;
    rt::check!(
        ValidateSnapshot(HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()), 3),
        V8_Fatal,
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId(heap_profiler, &raw mut replacement as *mut rt::c_void),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(&replacement)");
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_String_(PersistentBase_String_::Get(&raw const wrapper.base, isolate)),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))");
    let _cmp = CmpEQImpl_u32_u32(
        HeapProfiler::kUnknownObjectId,
        HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native2)");
    HeapProfiler::RemoveBuildEmbedderGraphCallback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
    rt::check!(
        ValidateSnapshot(HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()), 3),
        V8_Fatal,
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let _cmp = CmpEQImpl_u32_u32(
        HeapProfiler::kUnknownObjectId,
        HeapProfiler::GetObjectId(heap_profiler, &raw mut replacement as *mut rt::c_void),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&replacement)");
}

pub static register_test_NativeSnapshotObjectIdReplaced: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeSnapshotObjectIdReplaced() {
    CcTest::ctor(
        register_test_NativeSnapshotObjectIdReplaced.p(),
        Some(TestNativeSnapshotObjectIdReplaced),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectIdReplaced".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NativeSnapshotObjectIdReplaced.p());
}

pub unsafe fn TestNativeSnapshotObjectIdUnmerged() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let mut wrapper = Persistent_String_::new_String_(isolate, v8_str(c"wrapper".as_ptr()));
    let _wrapper = rt::guard(&raw mut wrapper);
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut replacement: i32 = 0;
    let mut parameter = EmbedderGraphBuilderForNativeSnapshotObjectId_BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    let callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)> =
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::BuildEmbedderGraph);
    HeapProfiler::AddBuildEmbedderGraphCallback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
    rt::check!(
        ValidateSnapshot(HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()), 3),
        V8_Fatal,
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let wrapper_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, wrapper_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != wrapper_id");
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_String_(PersistentBase_String_::Get(&raw const wrapper.base, isolate)),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))");
    // The old native object stays in the graph without its former wrapper.
    parameter.native1 = &raw mut native2 as *mut rt::c_void;
    parameter.native2 = &raw mut replacement as *mut rt::c_void;
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let unmerged_id = HeapProfiler::GetObjectId(heap_profiler, &raw mut native2 as *mut rt::c_void);
    let _cmp = CmpNEImpl_u32_u32(HeapProfiler::kUnknownObjectId, unmerged_id);
    rt::check!(_cmp, V8_Fatal, c"v8::HeapProfiler::kUnknownObjectId != unmerged_id");
    let _cmp = CmpNEImpl_u32_u32(wrapper_id, unmerged_id);
    rt::check!(_cmp, V8_Fatal, c"wrapper_id != unmerged_id");
    rt::check!(
        !HeapSnapshot::GetNodeById(snapshot, unmerged_id).is_null(),
        V8_Fatal,
        c"(snapshot->GetNodeById(unmerged_id)) != nullptr"
    );
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId(heap_profiler, &raw mut replacement as *mut rt::c_void),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(&replacement)");
    let _cmp = CmpEQImpl_u32_u32(
        wrapper_id,
        HeapProfiler::GetObjectId_Local_Value(
            heap_profiler,
            Local_Value::new_String_(PersistentBase_String_::Get(&raw const wrapper.base, isolate)),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))");
    rt::check!(
        !HeapSnapshot::GetNodeById(snapshot, wrapper_id).is_null(),
        V8_Fatal,
        c"(snapshot->GetNodeById(wrapper_id)) != nullptr"
    );
    HeapProfiler::RemoveBuildEmbedderGraphCallback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
}

pub static register_test_NativeSnapshotObjectIdUnmerged: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeSnapshotObjectIdUnmerged() {
    CcTest::ctor(
        register_test_NativeSnapshotObjectIdUnmerged.p(),
        Some(TestNativeSnapshotObjectIdUnmerged),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectIdUnmerged".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NativeSnapshotObjectIdUnmerged.p());
}

pub unsafe fn TestDeleteAllHeapSnapshots() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
    rt::check!(
        !HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()).is_null(),
        V8_Fatal,
        c"heap_profiler->TakeHeapSnapshot()"
    );
    let _cmp = CmpEQImpl_i32_i32(1, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetSnapshotCount()");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
    rt::check!(
        !HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()).is_null(),
        V8_Fatal,
        c"heap_profiler->TakeHeapSnapshot()"
    );
    rt::check!(
        !HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()).is_null(),
        V8_Fatal,
        c"heap_profiler->TakeHeapSnapshot()"
    );
    let _cmp = CmpEQImpl_i32_i32(2, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"2 == heap_profiler->GetSnapshotCount()");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
}

pub static register_test_DeleteAllHeapSnapshots: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeleteAllHeapSnapshots() {
    CcTest::ctor(
        register_test_DeleteAllHeapSnapshots.p(),
        Some(TestDeleteAllHeapSnapshots),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"DeleteAllHeapSnapshots".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DeleteAllHeapSnapshots.p());
}

pub unsafe fn FindHeapSnapshot(profiler: *mut HeapProfiler, snapshot: *const HeapSnapshot) -> bool {
    let length = HeapProfiler::GetSnapshotCount(profiler);
    for i in 0..length {
        if snapshot == HeapProfiler::GetHeapSnapshot(profiler, i) {
            return true;
        }
    }
    false
}

pub unsafe fn TestDeleteHeapSnapshot() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
    let s1 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(!s1.is_null(), V8_Fatal, c"s1");
    let _cmp = CmpEQImpl_i32_i32(1, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetSnapshotCount()");
    rt::check!(FindHeapSnapshot(heap_profiler, s1), V8_Fatal, c"FindHeapSnapshot(heap_profiler, s1)");
    HeapSnapshot::Delete(s1 as *mut HeapSnapshot);
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
    rt::check!(!FindHeapSnapshot(heap_profiler, s1), V8_Fatal, c"!FindHeapSnapshot(heap_profiler, s1)");
    let s2 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(!s2.is_null(), V8_Fatal, c"s2");
    let _cmp = CmpEQImpl_i32_i32(1, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetSnapshotCount()");
    rt::check!(FindHeapSnapshot(heap_profiler, s2), V8_Fatal, c"FindHeapSnapshot(heap_profiler, s2)");
    let s3 = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(!s3.is_null(), V8_Fatal, c"s3");
    let _cmp = CmpEQImpl_i32_i32(2, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"2 == heap_profiler->GetSnapshotCount()");
    let _cmp = CmpNEImpl_1370(s2, s3);
    rt::check!(_cmp, V8_Fatal, c"s2 != s3");
    rt::check!(FindHeapSnapshot(heap_profiler, s3), V8_Fatal, c"FindHeapSnapshot(heap_profiler, s3)");
    HeapSnapshot::Delete(s2 as *mut HeapSnapshot);
    let _cmp = CmpEQImpl_i32_i32(1, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"1 == heap_profiler->GetSnapshotCount()");
    rt::check!(!FindHeapSnapshot(heap_profiler, s2), V8_Fatal, c"!FindHeapSnapshot(heap_profiler, s2)");
    rt::check!(FindHeapSnapshot(heap_profiler, s3), V8_Fatal, c"FindHeapSnapshot(heap_profiler, s3)");
    HeapSnapshot::Delete(s3 as *mut HeapSnapshot);
    let _cmp = CmpEQImpl_i32_i32(0, HeapProfiler::GetSnapshotCount(heap_profiler));
    rt::check!(_cmp, V8_Fatal, c"0 == heap_profiler->GetSnapshotCount()");
    rt::check!(!FindHeapSnapshot(heap_profiler, s3), V8_Fatal, c"!FindHeapSnapshot(heap_profiler, s3)");
}

pub static register_test_DeleteHeapSnapshot: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeleteHeapSnapshot() {
    CcTest::ctor(
        register_test_DeleteHeapSnapshot.p(),
        Some(TestDeleteHeapSnapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"DeleteHeapSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_DeleteHeapSnapshot.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver_vtable {
    pub GetName: unsafe fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut ContextNameResolver),
    pub delete: unsafe fn(*mut ContextNameResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver {
    pub base: HeapProfiler_ContextNameResolver,
}

pub static ContextNameResolver_VTABLE: rt::Const<(rt::VTable<ContextNameResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextNameResolver_vtable {
            GetName: |p0, p1| unsafe { ContextNameResolver::GetName(p0, rt::same_bytes(p1)) },
            destroy: ContextNameResolver::dtor,
            delete: |p0| unsafe {
                ContextNameResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ContextNameResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: HeapProfiler_ContextNameResolver::new() };
        this.base.vptr = &raw const ContextNameResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        HeapProfiler_ContextNameResolver::dtor(this as *mut HeapProfiler_ContextNameResolver);
    }

    #[inline]
    pub unsafe fn GetName(this: *mut Self, context: Local_Context) -> *const i8 { c"Native context name".as_ptr() }
}

pub unsafe fn TestContextNameSimple() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"document = { URL:\"abcdefgh\" };".as_ptr());
    let mut name_resolver = ContextNameResolver::new();
    let snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        &raw mut name_resolver as *mut HeapProfiler_ContextNameResolver,
        true,
        false,
    );
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let native_context = GetNativeContext(snapshot);
    rt::check!(!native_context.is_null(), V8_Fatal, c"(native_context) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), c"system / NativeContext / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_1.live(), {
            string::ctor_0(t_2.p(), GetName_HeapGraphNode_ptr(native_context), rt::zeroed!(allocator_i8));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"system / NativeContext / Native context name\") == std::string(GetName(native_context))"
    );
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"(global) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        string::ctor_0(t_3.p(), c"Object [JSGlobalObject] / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_3.live(), {
            string::ctor_0(t_4.p(), GetName_HeapGraphNode_ptr(global), rt::zeroed!(allocator_i8));
            t_4.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"Object [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"global_proxy".as_ptr(),
    );
    rt::check!(!global_proxy.is_null(), V8_Fatal, c"(global_proxy) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        string::ctor_0(t_5.p(), c"Object [JSGlobalProxy] / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_5.live(), {
            string::ctor_0(t_6.p(), GetName_HeapGraphNode_ptr(global_proxy), rt::zeroed!(allocator_i8));
            t_6.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"Object [JSGlobalProxy] / Native context name\") == std::string(GetName(global_proxy))"
    );
}

pub static register_test_ContextNameSimple: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ContextNameSimple() {
    CcTest::ctor(
        register_test_ContextNameSimple.p(),
        Some(TestContextNameSimple),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ContextNameSimple".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ContextNameSimple.p());
}

pub unsafe fn TestContextName() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_constructor = FunctionTemplate::New(
        isolate,
        None,
        Local_Data::new(),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::SetClassName(
        Local_FunctionTemplate::op_arrow(&raw const global_constructor),
        v8_str(c"MyGlobal".as_ptr()),
    );
    let global_template = ObjectTemplate::New(isolate, global_constructor);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor_Isolate_ptr(
        &raw mut env,
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        global_template,
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"document = { URL:\"abcdefgh\" };".as_ptr());
    let mut name_resolver = ContextNameResolver::new();
    let snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        &raw mut name_resolver as *mut HeapProfiler_ContextNameResolver,
        true,
        false,
    );
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let native_context = GetNativeContext(snapshot);
    rt::check!(!native_context.is_null(), V8_Fatal, c"(native_context) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), c"system / NativeContext / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_1.live(), {
            string::ctor_0(t_2.p(), GetName_HeapGraphNode_ptr(native_context), rt::zeroed!(allocator_i8));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"system / NativeContext / Native context name\") == std::string(GetName(native_context))"
    );
    let global = GetGlobalObject(snapshot, false);
    rt::check!(!global.is_null(), V8_Fatal, c"(global) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        string::ctor_0(t_3.p(), c"MyGlobal [JSGlobalObject] / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_3.live(), {
            string::ctor_0(t_4.p(), GetName_HeapGraphNode_ptr(global), rt::zeroed!(allocator_i8));
            t_4.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"MyGlobal [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"global_proxy".as_ptr(),
    );
    rt::check!(!global_proxy.is_null(), V8_Fatal, c"(global_proxy) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        string::ctor_0(t_5.p(), c"MyGlobal [JSGlobalProxy] / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_5.live(), {
            string::ctor_0(t_6.p(), GetName_HeapGraphNode_ptr(global_proxy), rt::zeroed!(allocator_i8));
            t_6.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"MyGlobal [JSGlobalProxy] / Native context name\") == std::string(GetName(global_proxy))"
    );
}

pub static register_test_ContextName: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ContextName() {
    CcTest::ctor(
        register_test_ContextName.p(),
        Some(TestContextName),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ContextName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ContextName.p());
}

pub unsafe fn TestContextNameDetached() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_constructor = FunctionTemplate::New(
        isolate,
        None,
        Local_Data::new(),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::SetClassName(
        Local_FunctionTemplate::op_arrow(&raw const global_constructor),
        v8_str(c"MyGlobal".as_ptr()),
    );
    let global_template = ObjectTemplate::New(isolate, global_constructor);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor_Isolate_ptr(
        &raw mut env,
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        global_template,
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"document = { URL:\"abcdefgh\" };".as_ptr());
    Context::DetachGlobal(LocalContext::op_arrow(&raw mut env));
    let mut name_resolver = ContextNameResolver::new();
    let snapshot = HeapProfiler::TakeHeapSnapshot_ActivityControl_ptr(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        &raw mut name_resolver as *mut HeapProfiler_ContextNameResolver,
        true,
        false,
    );
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let native_context = GetNativeContext(snapshot);
    rt::check!(!native_context.is_null(), V8_Fatal, c"(native_context) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        string::ctor_0(t_1.p(), c"system / NativeContext / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_1.live(), {
            string::ctor_0(t_2.p(), GetName_HeapGraphNode_ptr(native_context), rt::zeroed!(allocator_i8));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"system / NativeContext / Native context name\") == std::string(GetName(native_context))"
    );
    let global = GetGlobalObject(snapshot, false);
    rt::check!(!global.is_null(), V8_Fatal, c"(global) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        string::ctor_0(t_3.p(), c"MyGlobal [JSGlobalObject] / Native context name".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_3.live(), {
            string::ctor_0(t_4.p(), GetName_HeapGraphNode_ptr(global), rt::zeroed!(allocator_i8));
            t_4.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"MyGlobal [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"global_proxy".as_ptr(),
    );
    rt::check!(!global_proxy.is_null(), V8_Fatal, c"(global_proxy) != nullptr");
    let _cmp: bool = {
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        string::ctor_0(t_5.p(), c"Object [JSGlobalProxy] / <detached>".as_ptr(), rt::zeroed!(allocator_i8));
        CmpEQImpl_string_ref_string_ref(t_5.live(), {
            string::ctor_0(t_6.p(), GetName_HeapGraphNode_ptr(global_proxy), rt::zeroed!(allocator_i8));
            t_6.live()
        })
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string(\"Object [JSGlobalProxy] / <detached>\") == std::string(GetName(global_proxy))"
    );
}

pub static register_test_ContextNameDetached: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ContextNameDetached() {
    CcTest::ctor(
        register_test_ContextNameDetached.p(),
        Some(TestContextNameDetached),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ContextNameDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ContextNameDetached.p());
}

pub unsafe fn TestGlobalObjectFields() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"obj = {};".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let global_proxy = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"global_proxy".as_ptr(),
    );
    rt::check!(!global_proxy.is_null(), V8_Fatal, c"global_proxy");
}

pub static register_test_GlobalObjectFields: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GlobalObjectFields() {
    CcTest::ctor(
        register_test_GlobalObjectFields.p(),
        Some(TestGlobalObjectFields),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GlobalObjectFields".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GlobalObjectFields.p());
}

pub unsafe fn TestNoHandleLeaks() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"document = { URL:\"abcdefgh\" };".as_ptr());
    let isolate = CcTest::i_isolate();
    let count_before = crate::src::handles::handles::HandleScope::NumberOfHandles(isolate);
    HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    let count_after = crate::src::handles::handles::HandleScope::NumberOfHandles(isolate);
    let _cmp = CmpEQImpl_i32_i32(count_before, count_after);
    rt::check!(_cmp, V8_Fatal, c"count_before == count_after");
}

pub static register_test_NoHandleLeaks: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NoHandleLeaks() {
    CcTest::ctor(
        register_test_NoHandleLeaks.p(),
        Some(TestNoHandleLeaks),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NoHandleLeaks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NoHandleLeaks.p());
}

pub unsafe fn TestNodesIteration() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    // Verify that we can find this object by iteration.
    let nodes_count = HeapSnapshot::GetNodesCount(snapshot);
    let mut count: i32 = 0;
    for i in 0..nodes_count {
        if HeapSnapshot::GetNode(snapshot, i) == global {
            count = count.wrapping_add(1);
        }
    }
    let _cmp = CmpEQImpl_i32_i32(1, count);
    rt::check!(_cmp, V8_Fatal, c"1 == count");
}

pub static register_test_NodesIteration: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NodesIteration() {
    CcTest::ctor(
        register_test_NodesIteration.p(),
        Some(TestNodesIteration),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NodesIteration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NodesIteration.p());
}

pub unsafe fn TestGetHeapValueForNode() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"a = { s_prop: 'value', n_prop: 'value2' };".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(
        Value::IsObject(Local_Value::op_arrow(&HeapProfiler::FindObjectById(
            heap_profiler,
            HeapGraphNode::GetId(global)
        ))),
        V8_Fatal,
        c"heap_profiler->FindObjectById(global->GetId())->IsObject()"
    );
    let js_global = GetHiddenPrototype(
        LocalContext::isolate(&raw const env),
        Context::Global(LocalContext::op_arrow(&raw mut env)),
    );
    let _cmp = CmpEQImpl_Local_Object_ref_Local_Value_ref(
        &raw const js_global,
        &HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(global)),
    );
    rt::check!(_cmp, V8_Fatal, c"js_global == heap_profiler->FindObjectById(global->GetId())");
    let obj = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    rt::check!(
        Value::IsObject(Local_Value::op_arrow(&HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(obj)))),
        V8_Fatal,
        c"heap_profiler->FindObjectById(obj->GetId())->IsObject()"
    );
    let js_obj: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"a".as_ptr())),
    ))
    .As_Object();
    let _cmp = CmpEQImpl_Local_Object_ref_Local_Value_ref(
        &raw const js_obj,
        &HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(obj)),
    );
    rt::check!(_cmp, V8_Fatal, c"js_obj == heap_profiler->FindObjectById(obj->GetId())");
    let s_prop = GetProperty(
        LocalContext::isolate(&raw const env),
        obj,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"s_prop".as_ptr(),
    );
    let js_s_prop: Local_String_ = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_obj),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"s_prop".as_ptr())),
    ))
    .As_String_();
    let _cmp = CmpEQImpl_1f0c(
        &raw const js_s_prop,
        &HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(s_prop)),
    );
    rt::check!(_cmp, V8_Fatal, c"js_s_prop == heap_profiler->FindObjectById(s_prop->GetId())");
    let n_prop = GetProperty(
        LocalContext::isolate(&raw const env),
        obj,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"n_prop".as_ptr(),
    );
    let js_n_prop: Local_String_ = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_obj),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"n_prop".as_ptr())),
    ))
    .As_String_();
    let _cmp = CmpEQImpl_1f0c(
        &raw const js_n_prop,
        &HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(n_prop)),
    );
    rt::check!(_cmp, V8_Fatal, c"js_n_prop == heap_profiler->FindObjectById(n_prop->GetId())");
}

pub static register_test_GetHeapValueForNode: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GetHeapValueForNode() {
    CcTest::ctor(
        register_test_GetHeapValueForNode.p(),
        Some(TestGetHeapValueForNode),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetHeapValueForNode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GetHeapValueForNode.p());
}

pub unsafe fn TestGetHeapValueForDeletedObject() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // It is impossible to delete a global property, so we are about to delete a
    // property of the "a" object. Also, the "p" object can't be an empty one
    // because the empty object is static and isn't actually deleted.
    CompileRun(c"a = { p: { r: {} } };".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let obj = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"a".as_ptr(),
    );
    let prop = GetProperty(
        LocalContext::isolate(&raw const env),
        obj,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"p".as_ptr(),
    );
    {
        // Perform the check inside a nested local scope to avoid creating a
        // reference to the object we are deleting.
        let _inner_scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
        rt::check!(
            Value::IsObject(Local_Value::op_arrow(&HeapProfiler::FindObjectById(
                heap_profiler,
                HeapGraphNode::GetId(prop)
            ))),
            V8_Fatal,
            c"heap_profiler->FindObjectById(prop->GetId())->IsObject()"
        );
    }
    CompileRun(c"delete a.p;".as_ptr());
    {
        // Exclude the stack during object finding, so that conservative stack
        // scanning may not accidentally mark the object as reachable.
        let heap = crate::src::execution::isolate::Isolate::heap(
            LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate
        );
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, heap);
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        rt::check!(
            HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(prop)).base.base.IsEmpty(),
            V8_Fatal,
            c"heap_profiler->FindObjectById(prop->GetId()).IsEmpty()"
        );
    }
}

pub static register_test_GetHeapValueForDeletedObject: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GetHeapValueForDeletedObject() {
    CcTest::ctor(
        register_test_GetHeapValueForDeletedObject.p(),
        Some(TestGetHeapValueForDeletedObject),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetHeapValueForDeletedObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GetHeapValueForDeletedObject.p());
}

pub unsafe fn StringCmp(ref_: *const i8, act: Tagged_String_) -> i32 {
    let mut s_act = crate::src::objects::string::String_::ToCString(act.op_arrow(), std::ptr::null_mut::<usize>());
    let _s_act = rt::guard(&raw mut s_act);
    let result = strcmp(ref_, s_act.get());
    if result != 0 {
        rt::fprintf(*stderr.p(), c"Expected: \"%s\", Actual: \"%s\"\n".as_ptr(), rt::va!(ref_, s_act.get()));
    }
    result
}

pub unsafe fn TestGetConstructor() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let i_isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    CompileRun(c"function Constructor1() {};\nvar obj1 = new Constructor1();\nvar Constructor2 = function() {};\nvar obj2 = new Constructor2();\nvar obj3 = {};\nobj3.__proto__ = { constructor: function Constructor3() {} };\nvar obj4 = {};\n// Slow properties\nfor (var i=0; i<2000; ++i) obj4[\"p\" + i] = i;\nobj4.__proto__ = { constructor: function Constructor4() {} };\nvar obj5 = {};\nvar obj6 = {};\nobj6.constructor = 6;".as_ptr());
    let js_global = GetHiddenPrototype(
        LocalContext::isolate(&raw const env),
        Context::Global(LocalContext::op_arrow(&raw mut env)),
    );
    let obj1: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj1".as_ptr())),
    ))
    .As_Object();
    let js_obj1 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj1), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        !V8HeapExplorer::GetConstructor(i_isolate, Tagged_JSReceiver::new_JSObject(js_obj1.op_deref())).base.is_null(),
        V8_Fatal,
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj1).is_null()"
    );
    let obj2: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj2".as_ptr())),
    ))
    .As_Object();
    let js_obj2 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj2), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        !V8HeapExplorer::GetConstructor(i_isolate, Tagged_JSReceiver::new_JSObject(js_obj2.op_deref())).base.is_null(),
        V8_Fatal,
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj2).is_null()"
    );
    let obj3: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj3".as_ptr())),
    ))
    .As_Object();
    let js_obj3 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj3), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        !V8HeapExplorer::GetConstructor(i_isolate, Tagged_JSReceiver::new_JSObject(js_obj3.op_deref())).base.is_null(),
        V8_Fatal,
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj3).is_null()"
    );
    let obj4: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj4".as_ptr())),
    ))
    .As_Object();
    let js_obj4 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj4), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        !V8HeapExplorer::GetConstructor(i_isolate, Tagged_JSReceiver::new_JSObject(js_obj4.op_deref())).base.is_null(),
        V8_Fatal,
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj4).is_null()"
    );
    let obj5: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj5".as_ptr())),
    ))
    .As_Object();
    let js_obj5 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj5), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        V8HeapExplorer::GetConstructor(i_isolate, Tagged_JSReceiver::new_JSObject(js_obj5.op_deref())).base.is_null(),
        V8_Fatal,
        c"i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj5).is_null()"
    );
    let obj6: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj6".as_ptr())),
    ))
    .As_Object();
    let js_obj6 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj6), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        V8HeapExplorer::GetConstructor(i_isolate, Tagged_JSReceiver::new_JSObject(js_obj6.op_deref())).base.is_null(),
        V8_Fatal,
        c"i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj6).is_null()"
    );
}

pub static register_test_GetConstructor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GetConstructor() {
    CcTest::ctor(
        register_test_GetConstructor.p(),
        Some(TestGetConstructor),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetConstructor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GetConstructor.p());
}

pub unsafe fn TestGetConstructorName() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let i_isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    CompileRun(c"function Constructor1() {};\nvar obj1 = new Constructor1();\nvar Constructor2 = function() {};\nvar obj2 = new Constructor2();\nvar obj3 = {};\nobj3.__proto__ = { constructor: function Constructor3() {} };\nvar obj4 = {};\n// Slow properties\nfor (var i=0; i<2000; ++i) obj4[\"p\" + i] = i;\nobj4.__proto__ = { constructor: function Constructor4() {} };\nvar obj5 = {};\nvar obj6 = {};\nobj6.constructor = 6;".as_ptr());
    let js_global = GetHiddenPrototype(
        LocalContext::isolate(&raw const env),
        Context::Global(LocalContext::op_arrow(&raw mut env)),
    );
    let obj1: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj1".as_ptr())),
    ))
    .As_Object();
    let js_obj1 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj1), false),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpEQImpl_i32_i32(
        0,
        StringCmp(c"Constructor1".as_ptr(), V8HeapExplorer::GetConstructorName(i_isolate, js_obj1.op_deref())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == StringCmp(\"Constructor1\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj1))"
    );
    let obj2: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj2".as_ptr())),
    ))
    .As_Object();
    let js_obj2 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj2), false),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpEQImpl_i32_i32(
        0,
        StringCmp(c"Constructor2".as_ptr(), V8HeapExplorer::GetConstructorName(i_isolate, js_obj2.op_deref())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == StringCmp(\"Constructor2\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj2))"
    );
    let obj3: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj3".as_ptr())),
    ))
    .As_Object();
    let js_obj3 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj3), false),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpEQImpl_i32_i32(
        0,
        StringCmp(c"Constructor3".as_ptr(), V8HeapExplorer::GetConstructorName(i_isolate, js_obj3.op_deref())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == StringCmp(\"Constructor3\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj3))"
    );
    let obj4: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj4".as_ptr())),
    ))
    .As_Object();
    let js_obj4 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj4), false),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpEQImpl_i32_i32(
        0,
        StringCmp(c"Constructor4".as_ptr(), V8HeapExplorer::GetConstructorName(i_isolate, js_obj4.op_deref())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == StringCmp(\"Constructor4\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj4))"
    );
    let obj5: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj5".as_ptr())),
    ))
    .As_Object();
    let js_obj5 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj5), false),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpEQImpl_i32_i32(
        0,
        StringCmp(c"Object".as_ptr(), V8HeapExplorer::GetConstructorName(i_isolate, js_obj5.op_deref())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == StringCmp(\"Object\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj5))"
    );
    let obj6: Local_Object = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const js_global),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"obj6".as_ptr())),
    ))
    .As_Object();
    let js_obj6 = Cast_JSObject_JSReceiver_DirectHandle(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj6), false),
        SourceLocation::CurrentIfDebug(),
    );
    let _cmp = CmpEQImpl_i32_i32(
        0,
        StringCmp(c"Object".as_ptr(), V8HeapExplorer::GetConstructorName(i_isolate, js_obj6.op_deref())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == StringCmp(\"Object\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj6))"
    );
}

pub static register_test_GetConstructorName: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GetConstructorName() {
    CcTest::ctor(
        register_test_GetConstructorName.p(),
        Some(TestGetConstructorName),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetConstructorName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_GetConstructorName.p());
}

pub unsafe fn TestFastCaseAccessors() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"var obj1 = {};\nobj1.__defineGetter__('propWithGetter', function Y() {\n  return 42;\n});\nobj1.__defineSetter__('propWithSetter', function Z(value) {\n  return this.value_ = value;\n});\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    let obj1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"obj1".as_ptr(),
    );
    rt::check!(!obj1.is_null(), V8_Fatal, c"obj1");
    let mut func: *const HeapGraphNode = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"get propWithGetter".as_ptr(),
    );
    rt::check!(!func.is_null(), V8_Fatal, c"func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"set propWithGetter".as_ptr(),
    );
    rt::check!(func.is_null(), V8_Fatal, c"!func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"set propWithSetter".as_ptr(),
    );
    rt::check!(!func.is_null(), V8_Fatal, c"func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"get propWithSetter".as_ptr(),
    );
    rt::check!(func.is_null(), V8_Fatal, c"!func");
}

pub static register_test_FastCaseAccessors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FastCaseAccessors() {
    CcTest::ctor(
        register_test_FastCaseAccessors.p(),
        Some(TestFastCaseAccessors),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"FastCaseAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_FastCaseAccessors.p());
}

pub unsafe fn TestFastCaseRedefinedAccessors() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"var obj1 = {};\nObject.defineProperty(obj1, 'prop', {   get: function() { return 42; },\n  set: function(value) { return this.prop_ = value; },\n  configurable: true,\n  enumerable: true,\n});\nObject.defineProperty(obj1, 'prop', {   get: function() { return 153; },\n  set: function(value) { return this.prop_ = value; },\n  configurable: true,\n  enumerable: true,\n});\n".as_ptr());
    let js_global = GetHiddenPrototype(
        LocalContext::isolate(&raw const env),
        Context::Global(LocalContext::op_arrow(&raw mut env)),
    );
    let js_obj1 = Utils::OpenHandle_Object_ptr(
        Local_Object::op_deref(
            &MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const js_global),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"obj1".as_ptr())),
            ))
            .As_Object(),
        ),
        false,
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    let obj1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"obj1".as_ptr(),
    );
    rt::check!(!obj1.is_null(), V8_Fatal, c"obj1");
    let mut func: *const HeapGraphNode = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"get prop".as_ptr(),
    );
    rt::check!(!func.is_null(), V8_Fatal, c"func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"set prop".as_ptr(),
    );
    rt::check!(!func.is_null(), V8_Fatal, c"func");
}

pub static register_test_FastCaseRedefinedAccessors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FastCaseRedefinedAccessors() {
    CcTest::ctor(
        register_test_FastCaseRedefinedAccessors.p(),
        Some(TestFastCaseRedefinedAccessors),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"FastCaseRedefinedAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_FastCaseRedefinedAccessors.p());
}

pub unsafe fn TestSlowCaseAccessors() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"var obj1 = {};\nfor (var i = 0; i < 100; ++i) obj1['z' + i] = {};obj1.__defineGetter__('propWithGetter', function Y() {\n  return 42;\n});\nobj1.__defineSetter__('propWithSetter', function Z(value) {\n  return this.value_ = value;\n});\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    let obj1 = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"obj1".as_ptr(),
    );
    rt::check!(!obj1.is_null(), V8_Fatal, c"obj1");
    let mut func: *const HeapGraphNode = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"get propWithGetter".as_ptr(),
    );
    rt::check!(!func.is_null(), V8_Fatal, c"func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"set propWithGetter".as_ptr(),
    );
    rt::check!(func.is_null(), V8_Fatal, c"!func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"set propWithSetter".as_ptr(),
    );
    rt::check!(!func.is_null(), V8_Fatal, c"func");
    func = GetProperty(
        LocalContext::isolate(&raw const env),
        obj1,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"get propWithSetter".as_ptr(),
    );
    rt::check!(func.is_null(), V8_Fatal, c"!func");
}

pub static register_test_SlowCaseAccessors: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SlowCaseAccessors() {
    CcTest::ctor(
        register_test_SlowCaseAccessors.p(),
        Some(TestSlowCaseAccessors),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SlowCaseAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SlowCaseAccessors.p());
}

pub unsafe fn TestHiddenPropertiesFastCase() {
    let isolate = CcTest::isolate();
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    CompileRun(c"function C(x) { this.a = this; this.b = x; }\nc = new C(2012);\n".as_ptr());
    let mut snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let mut global = GetGlobalObject(snapshot, true);
    let mut c = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"c".as_ptr());
    rt::check!(!c.is_null(), V8_Fatal, c"c");
    let mut hidden_props =
        GetProperty(isolate, c, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"<symbol key>".as_ptr());
    rt::check!(hidden_props.is_null(), V8_Fatal, c"!hidden_props");
    let cHandle = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"c".as_ptr())),
    ));
    rt::check!(
        !cHandle.base.base.IsEmpty() && Value::IsObject(Local_Value::op_arrow(&raw const cHandle)),
        V8_Fatal,
        c"!cHandle.IsEmpty() && cHandle->IsObject()"
    );
    Maybe_bool::FromJust(&mut Object::SetPrivate(
        Local_Object::op_arrow(&MaybeLocal_Object::ToLocalChecked(&mut Value::ToObject(
            Local_Value::op_arrow(&raw const cHandle),
            LocalContext::local(&raw const env),
        ))),
        LocalContext::local(&raw const env),
        Private::ForApi(LocalContext::isolate(&raw const env), v8_str(c"key".as_ptr())),
        Local_Value::new_String_(v8_str(c"val".as_ptr())),
    ));
    snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    global = GetGlobalObject(snapshot, true);
    c = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"c".as_ptr());
    rt::check!(!c.is_null(), V8_Fatal, c"c");
    hidden_props =
        GetProperty(isolate, c, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"<symbol key>".as_ptr());
    rt::check!(!hidden_props.is_null(), V8_Fatal, c"hidden_props");
}

pub static register_test_HiddenPropertiesFastCase: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HiddenPropertiesFastCase() {
    CcTest::ctor(
        register_test_HiddenPropertiesFastCase.p(),
        Some(TestHiddenPropertiesFastCase),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HiddenPropertiesFastCase".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HiddenPropertiesFastCase.p());
}

pub unsafe fn TestSymbolsAndPrivateClassFields() {
    let isolate = CcTest::isolate();
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    CompileRun(c"class C { #private = this; [Symbol('MySymbol')] = this; };\nc = new C;\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let c = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"c".as_ptr());
    rt::check!(!c.is_null(), V8_Fatal, c"c");
    let mut prop: *const HeapGraphNode =
        GetProperty(isolate, c, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"#private".as_ptr());
    rt::check!(!prop.is_null(), V8_Fatal, c"prop");
    prop =
        GetProperty(isolate, c, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"<symbol MySymbol>".as_ptr());
    rt::check!(!prop.is_null(), V8_Fatal, c"prop");
}

pub static register_test_SymbolsAndPrivateClassFields: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SymbolsAndPrivateClassFields() {
    CcTest::ctor(
        register_test_SymbolsAndPrivateClassFields.p(),
        Some(TestSymbolsAndPrivateClassFields),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SymbolsAndPrivateClassFields".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SymbolsAndPrivateClassFields.p());
}

pub unsafe fn TestAccessorInfo() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function foo(x) { }\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let foo = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"foo".as_ptr(),
    );
    rt::check!(!foo.is_null(), V8_Fatal, c"foo");
    let map = GetProperty(
        LocalContext::isolate(&raw const env),
        foo,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"map".as_ptr(),
    );
    rt::check!(!map.is_null(), V8_Fatal, c"map");
    let descriptors = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"descriptors".as_ptr(),
    );
    rt::check!(!descriptors.is_null(), V8_Fatal, c"descriptors");
    let length_name = GetProperty(
        LocalContext::isolate(&raw const env),
        descriptors,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"0".as_ptr(),
    );
    rt::check!(!length_name.is_null(), V8_Fatal, c"length_name");
    let _cmp: bool = {
        rt::temp!(t_1, String__Utf8Value);
        CmpEQImpl_i32_i32(
            0,
            strcmp(
                c"length".as_ptr(),
                String__Utf8Value::op_deref({
                    String__Utf8Value::ctor(
                        t_1.p(),
                        LocalContext::isolate(&raw const env),
                        Local_Value::new_String_(HeapGraphNode::GetName(length_name)),
                    );
                    t_1.live()
                }),
            ),
        )
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == strcmp(\"length\", *v8::String::Utf8Value(env.isolate(), length_name->GetName()))"
    );
    let length_accessor = GetProperty(
        LocalContext::isolate(&raw const env),
        descriptors,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"2".as_ptr(),
    );
    rt::check!(!length_accessor.is_null(), V8_Fatal, c"length_accessor");
    let _cmp: bool = {
        rt::temp!(t_2, String__Utf8Value);
        CmpEQImpl_i32_i32(
            0,
            strcmp(
                c"system / AccessorInfo".as_ptr(),
                String__Utf8Value::op_deref({
                    String__Utf8Value::ctor(
                        t_2.p(),
                        LocalContext::isolate(&raw const env),
                        Local_Value::new_String_(HeapGraphNode::GetName(length_accessor)),
                    );
                    t_2.live()
                }),
            ),
        )
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"0 == strcmp(\"system / AccessorInfo\", *v8::String::Utf8Value(env.isolate(), length_accessor->GetName()))"
    );
    let name = GetProperty(
        LocalContext::isolate(&raw const env),
        length_accessor,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"name".as_ptr(),
    );
    rt::check!(!name.is_null(), V8_Fatal, c"name");
}

pub static register_test_AccessorInfo: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AccessorInfo() {
    CcTest::ctor(
        register_test_AccessorInfo.p(),
        Some(TestAccessorInfo),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AccessorInfo".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AccessorInfo.p());
}

pub unsafe fn TestJSGeneratorObject() {
    let isolate = CcTest::isolate();
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    CompileRun(c"function* foo() { yield 1; }\ng = foo();\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let g = GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"g".as_ptr());
    rt::check!(!g.is_null(), V8_Fatal, c"g");
    let function = GetProperty(
        LocalContext::isolate(&raw const env),
        g,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"function".as_ptr(),
    );
    rt::check!(!function.is_null(), V8_Fatal, c"function");
    let context = GetProperty(
        LocalContext::isolate(&raw const env),
        g,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"context".as_ptr(),
    );
    rt::check!(!context.is_null(), V8_Fatal, c"context");
    let receiver = GetProperty(
        LocalContext::isolate(&raw const env),
        g,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"receiver".as_ptr(),
    );
    rt::check!(!receiver.is_null(), V8_Fatal, c"receiver");
    let parameters_and_registers = GetProperty(
        LocalContext::isolate(&raw const env),
        g,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"parameters_and_registers".as_ptr(),
    );
    rt::check!(!parameters_and_registers.is_null(), V8_Fatal, c"parameters_and_registers");
    let continuation = GetProperty(
        LocalContext::isolate(&raw const env),
        g,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"continuation".as_ptr(),
    );
    rt::check!(!continuation.is_null(), V8_Fatal, c"continuation");
}

pub static register_test_JSGeneratorObject: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JSGeneratorObject() {
    CcTest::ctor(
        register_test_JSGeneratorObject.p(),
        Some(TestJSGeneratorObject),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"JSGeneratorObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_JSGeneratorObject.p());
}

pub unsafe fn HasWeakEdge(node: *const HeapGraphNode) -> bool {
    let mut i: i32 = 0;
    while i < HeapGraphNode::GetChildrenCount(node) {
        let handle_edge = HeapGraphNode::GetChild(node, i);
        if crate::include::v8_profiler::HeapGraphEdge::GetType(handle_edge) as i32
            == crate::include::v8_profiler::HeapGraphEdge::kWeak as i32
        {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn HasWeakGlobalHandle() -> bool {
    let isolate = CcTest::isolate();
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let gc_roots = GetNode(HeapSnapshot::GetRoot(snapshot), HeapGraphNode::kSynthetic, c"(GC roots)".as_ptr());
    rt::check!(!gc_roots.is_null(), V8_Fatal, c"gc_roots");
    let global_handles = GetNode(gc_roots, HeapGraphNode::kSynthetic, c"(Global handles)".as_ptr());
    rt::check!(!global_handles.is_null(), V8_Fatal, c"global_handles");
    HasWeakEdge(global_handles)
}

pub unsafe fn TestWeakGlobalHandle() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    rt::check!(!HasWeakGlobalHandle(), V8_Fatal, c"!HasWeakGlobalHandle()");
    let mut handle = Global_Object::new();
    let _handle = rt::guard(&raw mut handle);
    PersistentBase_Object::Reset_Object(
        &raw mut handle.base,
        LocalContext::isolate(&raw const env),
        &Object::New(LocalContext::isolate(&raw const env)),
    );
    PersistentBase_Object::SetWeak(&raw mut handle.base);
    rt::check!(HasWeakGlobalHandle(), V8_Fatal, c"HasWeakGlobalHandle()");
}

pub static register_test_WeakGlobalHandle: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WeakGlobalHandle() {
    CcTest::ctor(
        register_test_WeakGlobalHandle.p(),
        Some(TestWeakGlobalHandle),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"WeakGlobalHandle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WeakGlobalHandle.p());
}

pub unsafe fn TestSfiAndJsFunctionWeakRefs() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"fun = (function (x) { return function () { return x + 1; } })(1);".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    let fun = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"fun".as_ptr(),
    );
    rt::check!(!HasWeakEdge(fun), V8_Fatal, c"!HasWeakEdge(fun)");
    let shared = GetProperty(
        LocalContext::isolate(&raw const env),
        fun,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"shared".as_ptr(),
    );
    rt::check!(!HasWeakEdge(shared), V8_Fatal, c"!HasWeakEdge(shared)");
}

pub static register_test_SfiAndJsFunctionWeakRefs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SfiAndJsFunctionWeakRefs() {
    CcTest::ctor(
        register_test_SfiAndJsFunctionWeakRefs.p(),
        Some(TestSfiAndJsFunctionWeakRefs),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SfiAndJsFunctionWeakRefs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SfiAndJsFunctionWeakRefs.p());
}

pub unsafe fn TestAllStrongGcRootsHaveNames() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"foo = {};".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let gc_roots = GetNode(HeapSnapshot::GetRoot(snapshot), HeapGraphNode::kSynthetic, c"(GC roots)".as_ptr());
    rt::check!(!gc_roots.is_null(), V8_Fatal, c"gc_roots");
    let strong_roots = GetNode(gc_roots, HeapGraphNode::kSynthetic, c"(Strong roots)".as_ptr());
    rt::check!(!strong_roots.is_null(), V8_Fatal, c"strong_roots");
    let mut i: i32 = 0;
    while i < HeapGraphNode::GetChildrenCount(strong_roots) {
        {
            let edge = HeapGraphNode::GetChild(strong_roots, i);
            let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_250f3(
                crate::include::v8_profiler::HeapGraphEdge::kInternal,
                crate::include::v8_profiler::HeapGraphEdge::GetType(edge),
            );
            rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphEdge::kInternal == edge->GetType()");
            let mut name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut name,
                LocalContext::isolate(&raw const env),
                crate::include::v8_profiler::HeapGraphEdge::GetName(edge),
            );
            let _name = rt::guard(&raw mut name);
            rt::check!(isalpha(*String__Utf8Value::op_deref(&raw mut name) as i32) != 0, V8_Fatal, c"isalpha(**name)");
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_AllStrongGcRootsHaveNames: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllStrongGcRootsHaveNames() {
    CcTest::ctor(
        register_test_AllStrongGcRootsHaveNames.p(),
        Some(TestAllStrongGcRootsHaveNames),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AllStrongGcRootsHaveNames".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllStrongGcRootsHaveNames.p());
}

pub unsafe fn TestNoRefsToNonEssentialEntries() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"global_object = {};\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let global_object = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"global_object".as_ptr(),
    );
    rt::check!(!global_object.is_null(), V8_Fatal, c"global_object");
    let properties = GetProperty(
        LocalContext::isolate(&raw const env),
        global_object,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"properties".as_ptr(),
    );
    rt::check!(properties.is_null(), V8_Fatal, c"!properties");
    let elements = GetProperty(
        LocalContext::isolate(&raw const env),
        global_object,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"elements".as_ptr(),
    );
    rt::check!(elements.is_null(), V8_Fatal, c"!elements");
}

pub static register_test_NoRefsToNonEssentialEntries: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NoRefsToNonEssentialEntries() {
    CcTest::ctor(
        register_test_NoRefsToNonEssentialEntries.p(),
        Some(TestNoRefsToNonEssentialEntries),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NoRefsToNonEssentialEntries".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NoRefsToNonEssentialEntries.p());
}

pub unsafe fn TestMapHasDescriptorsAndTransitions() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"obj = { a: 10 };\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let global_object = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"obj".as_ptr(),
    );
    rt::check!(!global_object.is_null(), V8_Fatal, c"global_object");
    let map = GetProperty(
        LocalContext::isolate(&raw const env),
        global_object,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"map".as_ptr(),
    );
    rt::check!(!map.is_null(), V8_Fatal, c"map");
    let own_descriptors = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"descriptors".as_ptr(),
    );
    rt::check!(!own_descriptors.is_null(), V8_Fatal, c"own_descriptors");
    let own_transitions = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"transitions".as_ptr(),
    );
    rt::check!(own_transitions.is_null(), V8_Fatal, c"!own_transitions");
}

pub static register_test_MapHasDescriptorsAndTransitions: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MapHasDescriptorsAndTransitions() {
    CcTest::ctor(
        register_test_MapHasDescriptorsAndTransitions.p(),
        Some(TestMapHasDescriptorsAndTransitions),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"MapHasDescriptorsAndTransitions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_MapHasDescriptorsAndTransitions.p());
}

pub unsafe fn TestManyLocalsInSharedContext() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let num_objects: i32 = 6000;
    CompileRun(c"var n = 6000;var result = [];result.push('(function outer() {');for (var i = 0; i < n; i++) {    var f = 'function f_' + i + '() { ';    if (i > 0)        f += 'f_' + (i - 1) + '();';    f += ' }';    result.push(f);}result.push('return f_' + (n - 1) + ';');result.push('})()');var ok = eval(result.join('\\n'));".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    let ok_object = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"ok".as_ptr(),
    );
    rt::check!(!ok_object.is_null(), V8_Fatal, c"ok_object");
    let context_object = GetProperty(
        LocalContext::isolate(&raw const env),
        ok_object,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"context".as_ptr(),
    );
    rt::check!(!context_object.is_null(), V8_Fatal, c"context_object");
    let _cmp = CmpEQImpl_i32_i32(
        (crate::src::objects::contexts::Context::MIN_CONTEXT_EXTENDED_SLOTS as i32)
            .wrapping_add(num_objects)
            .wrapping_sub(1),
        HeapGraphNode::GetChildrenCount(context_object),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"i::Context::MIN_CONTEXT_EXTENDED_SLOTS + num_objects - 1 == context_object->GetChildrenCount()"
    );
    // Check all the objects have got their names.
    // ... well check just every 15th because otherwise it's too slow in debug.
    let mut i: i32 = 0;
    while i < num_objects.wrapping_sub(1) {
        {
            rt::large!(var_name, array_i8_100);
            SNPrintF(span_i8::new_i8_100(var_name), c"f_%d".as_ptr(), rt::va!(i));
            let f_object = GetProperty(
                LocalContext::isolate(&raw const env),
                context_object,
                crate::include::v8_profiler::HeapGraphEdge::kContextVariable,
                array_i8_100::data(var_name),
            );
            rt::check!(!f_object.is_null(), V8_Fatal, c"f_object");
        }
        i = i.wrapping_add(15);
    }
}

pub static register_test_ManyLocalsInSharedContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ManyLocalsInSharedContext() {
    CcTest::ctor(
        register_test_ManyLocalsInSharedContext.p(),
        Some(TestManyLocalsInSharedContext),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ManyLocalsInSharedContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ManyLocalsInSharedContext.p());
}

pub unsafe fn TestAllocationSitesAreVisible() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    CompileRun(c"fun = function () { var a = [3, 2, 1]; return a; }\nfun();".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    rt::check!(!global.is_null(), V8_Fatal, c"global");
    let fun_code = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"fun".as_ptr(),
    );
    rt::check!(!fun_code.is_null(), V8_Fatal, c"fun_code");
    let feedback_cell = GetProperty(
        LocalContext::isolate(&raw const env),
        fun_code,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"feedback_cell".as_ptr(),
    );
    rt::check!(!feedback_cell.is_null(), V8_Fatal, c"feedback_cell");
    let vector = GetProperty(
        LocalContext::isolate(&raw const env),
        feedback_cell,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"value".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kCode, HeapGraphNode::GetType(vector));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kCode == vector->GetType()");
    let _cmp = CmpEQImpl_i32_i32(5, HeapGraphNode::GetChildrenCount(vector));
    rt::check!(_cmp, V8_Fatal, c"5 == vector->GetChildrenCount()");
    // The last value in the feedback vector should be the boilerplate,
    // found in AllocationSite.transition_info.
    let prop = HeapGraphNode::GetChild(vector, 4);
    let allocation_site = crate::include::v8_profiler::HeapGraphEdge::GetToNode(prop);
    let mut name = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut name,
        LocalContext::isolate(&raw const env),
        Local_Value::new_String_(HeapGraphNode::GetName(allocation_site)),
    );
    let _name = rt::guard(&raw mut name);
    let _cmp =
        CmpEQImpl_i32_i32(0, strcmp(c"system / AllocationSite".as_ptr(), String__Utf8Value::op_deref(&raw mut name)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"system / AllocationSite\", *name)");
    let transition_info = GetProperty(
        LocalContext::isolate(&raw const env),
        allocation_site,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"transition_info".as_ptr(),
    );
    rt::check!(!transition_info.is_null(), V8_Fatal, c"transition_info");
    let elements = GetProperty(
        LocalContext::isolate(&raw const env),
        transition_info,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"elements".as_ptr(),
    );
    rt::check!(!elements.is_null(), V8_Fatal, c"elements");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kCode, HeapGraphNode::GetType(elements));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kCode == elements->GetType()");
    let _cmp = CmpEQImpl_i32_i32(
        TaggedArrayBase_FixedArray_Object::SizeFor(3),
        HeapGraphNode::GetShallowSize(elements) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"i::FixedArray::SizeFor(3) == static_cast<int>(elements->GetShallowSize())");
    let array_val = HeapProfiler::FindObjectById(heap_profiler, HeapGraphNode::GetId(transition_info));
    rt::check!(Value::IsArray(Local_Value::op_arrow(&raw const array_val)), V8_Fatal, c"array_val->IsArray()");
    let array = Local_Array::Cast_Value(array_val);
    let _cmp = CmpEQImpl_u32_u32(3, Array::Length(Local_Array::op_arrow(&raw const array)));
    rt::check!(_cmp, V8_Fatal, c"3u == array->Length()");
    rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Integer::op_arrow(&Integer::New(isolate, 3)) as *const Value, LocalContext::local(&raw const env), MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local_Array::op_arrow(&raw const array) as *mut Object, LocalContext::local(&raw const env), Local_Value::new_Integer(Integer::New(isolate, 0)))))), V8_Fatal, c"v8::Integer::New(isolate, 3) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 0)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Integer::op_arrow(&Integer::New(isolate, 2)) as *const Value, LocalContext::local(&raw const env), MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local_Array::op_arrow(&raw const array) as *mut Object, LocalContext::local(&raw const env), Local_Value::new_Integer(Integer::New(isolate, 1)))))), V8_Fatal, c"v8::Integer::New(isolate, 2) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 1)) .ToLocalChecked()) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut Value::Equals(Local_Integer::op_arrow(&Integer::New(isolate, 1)) as *const Value, LocalContext::local(&raw const env), MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local_Array::op_arrow(&raw const array) as *mut Object, LocalContext::local(&raw const env), Local_Value::new_Integer(Integer::New(isolate, 2)))))), V8_Fatal, c"v8::Integer::New(isolate, 1) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 2)) .ToLocalChecked()) .FromJust()");
}

pub static register_test_AllocationSitesAreVisible: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocationSitesAreVisible() {
    CcTest::ctor(
        register_test_AllocationSitesAreVisible.p(),
        Some(TestAllocationSitesAreVisible),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AllocationSitesAreVisible".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocationSitesAreVisible.p());
}

pub unsafe fn TestJSFunctionHasCodeLink() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function foo(x, y) { return x + y; }\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let foo_func = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"foo".as_ptr(),
    );
    rt::check!(!foo_func.is_null(), V8_Fatal, c"foo_func");
    let code = GetProperty(
        LocalContext::isolate(&raw const env),
        foo_func,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"code".as_ptr(),
    );
    rt::check!(!code.is_null(), V8_Fatal, c"code");
}

pub static register_test_JSFunctionHasCodeLink: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JSFunctionHasCodeLink() {
    CcTest::ctor(
        register_test_JSFunctionHasCodeLink.p(),
        Some(TestJSFunctionHasCodeLink),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"JSFunctionHasCodeLink".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_JSFunctionHasCodeLink.p());
}

pub unsafe fn GetNodeByPath(
    isolate: *mut Isolate,
    snapshot: *const HeapSnapshot,
    path: *mut *const i8,
    depth: i32,
) -> *const HeapGraphNode {
    let mut node = HeapSnapshot::GetRoot(snapshot);
    for current_depth in 0..depth {
        let count = HeapGraphNode::GetChildrenCount(node);
        let mut i: i32 = 0;
        while i < count {
            {
                let edge = HeapGraphNode::GetChild(node, i);
                let to_node = crate::include::v8_profiler::HeapGraphEdge::GetToNode(edge);
                let mut edge_name = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(
                    &raw mut edge_name,
                    isolate,
                    crate::include::v8_profiler::HeapGraphEdge::GetName(edge),
                );
                let _edge_name = rt::guard(&raw mut edge_name);
                let mut node_name = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(
                    &raw mut node_name,
                    isolate,
                    Local_Value::new_String_(HeapGraphNode::GetName(to_node)),
                );
                let _node_name = rt::guard(&raw mut node_name);
                rt::large!(name, array_i8_100);
                SNPrintF(
                    span_i8::new_i8_100(name),
                    c"%s::%s".as_ptr(),
                    rt::va!(
                        String__Utf8Value::op_deref(&raw mut edge_name),
                        String__Utf8Value::op_deref(&raw mut node_name)
                    ),
                );
                if !strstr_i8_ptr_i8_ptr_f5909(array_i8_100::data(name), *path.offset(current_depth as isize)).is_null()
                {
                    node = to_node;
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
        if i == count {
            return std::ptr::null::<HeapGraphNode>();
        }
    }
    node
}

pub unsafe fn TestCheckCodeNames() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"var a = 1.1;".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let mut builtin_path1: [*const i8; 3] = [
        c"::(GC roots)".as_ptr(),
        c"::(Builtins)".as_ptr(),
        c"::system / Code / KeyedLoadIC_PolymorphicName (builtin)".as_ptr(),
    ];
    let mut node = GetNodeByPath(
        LocalContext::isolate(&raw const env),
        snapshot,
        &raw mut builtin_path1 as *mut *const i8,
        size_of::<[i8; 3]>() as i32,
    );
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let mut builtin_path2: [*const i8; 3] =
        [c"::(GC roots)".as_ptr(), c"::(Builtins)".as_ptr(), c"::system / Code / CompileLazy (builtin)".as_ptr()];
    node = GetNodeByPath(
        LocalContext::isolate(&raw const env),
        snapshot,
        &raw mut builtin_path2 as *mut *const i8,
        size_of::<[i8; 3]>() as i32,
    );
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let mut node_name = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut node_name,
        LocalContext::isolate(&raw const env),
        Local_Value::new_String_(HeapGraphNode::GetName(node)),
    );
    let _node_name = rt::guard(&raw mut node_name);
    let _cmp = CmpEQImpl_i32_i32(
        0,
        strcmp(c"system / Code / CompileLazy (builtin)".as_ptr(), String__Utf8Value::op_deref(&raw mut node_name)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"system / Code / CompileLazy (builtin)\", *node_name)");
}

pub static register_test_CheckCodeNames: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CheckCodeNames() {
    CcTest::ctor(
        register_test_CheckCodeNames.p(),
        Some(TestCheckCodeNames),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"CheckCodeNames".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CheckCodeNames.p());
}

pub static record_trace_tree_source: rt::Global<*const i8> = rt::Global::new(c"var topFunctions = [];\nvar global = this;\nfunction generateFunctions(width, depth) {\n  var script = [];\n  for (var i = 0; i < width; i++) {\n    for (var j = 0; j < depth; j++) {\n      script.push('function f_' + i + '_' + j + '(x) {\\n');\n      script.push('  try {\\n');\n      if (j < depth-2) {\n        script.push('    return f_' + i + '_' + (j+1) + '(x+1);\\n');\n      } else if (j == depth - 2) {\n        script.push('    return new f_' + i + '_' + (depth - 1) + '();\\n');\n      } else if (j == depth - 1) {\n        script.push('    this.ts = Date.now();\\n');\n      }\n      script.push('  } catch (e) {}\\n');\n      script.push('}\\n');\n      \n    }\n  }\n  var script = script.join('');\n  // throw script;\n  global.eval(script);\n  for (var i = 0; i < width; i++) {\n    topFunctions.push(this['f_' + i + '_0']);\n  }\n}\n\nvar width = 3;\nvar depth = 3;\ngenerateFunctions(width, depth);\nvar instances = [];\nfunction start() {\n  for (var i = 0; i < width; i++) {\n    instances.push(topFunctions[i](0));\n  }\n}\n\nfor (var i = 0; i < 100; i++) start();\n".as_ptr());

pub unsafe fn FindNode(tracker: *mut AllocationTracker, names: Vector_const_i8_ptr) -> *mut AllocationTraceNode {
    let mut node = AllocationTraceTree::root(AllocationTracker::trace_tree(tracker));
    let mut i: i32 = 0;
    while !node.is_null() && i < names.length() {
        let name = *names.op_index(i as usize);
        let children: *const vector_AllocationTraceNode_ptr = AllocationTraceNode::children(node);
        node = std::ptr::null_mut::<AllocationTraceNode>();
        for child in rt::values(
            vector_AllocationTraceNode_ptr::begin_const(children).__i_,
            vector_AllocationTraceNode_ptr::end_const(children).__i_,
        ) {
            let index = AllocationTraceNode::function_info_index(child);
            let info =
                *vector_FunctionInfo_ptr::op_index(AllocationTracker::function_info_list(tracker), index as usize);
            if !info.is_null() && strcmp((*info).name, name) == 0 {
                node = child;
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    node
}

pub unsafe fn TestArrayGrowLeftTrim() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    CompileRun(
        c"var a = [];\nfor (var i = 0; i < 5; ++i)\n    a[i] = i;\nfor (var i = 0; i < 3; ++i)\n    a.shift();\n"
            .as_ptr(),
    );
    let mut names: [*const i8; 1] = [rt::EMPTY.as_ptr()];
    let tracker = crate::src::profiler::heap_profiler::HeapProfiler::allocation_tracker(
        heap_profiler as *const crate::src::profiler::heap_profiler::HeapProfiler,
    );
    rt::check!(!tracker.is_null(), V8_Fatal, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::Print(AllocationTracker::trace_tree(tracker), tracker);
    let node = FindNode(tracker, ArrayVector_const_i8_ptr_1(&raw mut names));
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let _cmp = CmpGEImpl_u32_u32(AllocationTraceNode::allocation_count(node), 2);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_count() >= 2u");
    let _cmp = CmpGEImpl_u32_u32(AllocationTraceNode::allocation_size(node), 4 * 5);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_size() >= 4u * 5u");
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_ArrayGrowLeftTrim: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayGrowLeftTrim() {
    CcTest::ctor(
        register_test_ArrayGrowLeftTrim.p(),
        Some(TestArrayGrowLeftTrim),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ArrayGrowLeftTrim".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayGrowLeftTrim.p());
}

pub unsafe fn TestTrackHeapAllocationsWithInlining() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    CompileRun(*record_trace_tree_source.p());
    let tracker = crate::src::profiler::heap_profiler::HeapProfiler::allocation_tracker(
        heap_profiler as *const crate::src::profiler::heap_profiler::HeapProfiler,
    );
    rt::check!(!tracker.is_null(), V8_Fatal, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::Print(AllocationTracker::trace_tree(tracker), tracker);
    let mut names: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0_0".as_ptr()];
    let node = FindNode(tracker, ArrayVector_const_i8_ptr_3(&raw mut names));
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    // In lite mode, there is feedback and feedback metadata.
    let mut num_nodes = if (*v8_flags.p()).lite_mode.to_bool() { 6i32 } else { 8i32 } as u32;
    // Without forced source position collection, there is no source position
    // table.
    if (*v8_flags.p()).enable_lazy_source_positions.to_bool() {
        num_nodes = num_nodes.wrapping_sub(1);
    }
    let _cmp = CmpGEImpl_u32_u32(AllocationTraceNode::allocation_count(node), num_nodes);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_count() >= num_nodes");
    let _cmp = CmpGEImpl_u32_u32(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
    );
    rt::check!(_cmp, V8_Fatal, c"node->allocation_size() >= 4 * node->allocation_count()");
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_TrackHeapAllocationsWithInlining: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TrackHeapAllocationsWithInlining() {
    CcTest::ctor(
        register_test_TrackHeapAllocationsWithInlining.p(),
        Some(TestTrackHeapAllocationsWithInlining),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackHeapAllocationsWithInlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TrackHeapAllocationsWithInlining.p());
}

pub unsafe fn TestTrackHeapAllocationsWithoutInlining() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, false);
    // Disable inlining
    FlagValue_i32::Set(&raw mut (*v8_flags.p()).max_inlined_bytecode_size, 0);
    FlagValue_i32::Set(&raw mut (*v8_flags.p()).max_inlined_bytecode_size_small, 0);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    CompileRun(*record_trace_tree_source.p());
    let tracker = crate::src::profiler::heap_profiler::HeapProfiler::allocation_tracker(
        heap_profiler as *const crate::src::profiler::heap_profiler::HeapProfiler,
    );
    rt::check!(!tracker.is_null(), V8_Fatal, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::Print(AllocationTracker::trace_tree(tracker), tracker);
    let mut names: [*const i8; 5] =
        [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0_0".as_ptr(), c"f_0_1".as_ptr(), c"f_0_2".as_ptr()];
    let node = FindNode(tracker, ArrayVector_const_i8_ptr_5(&raw mut names));
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let _cmp = CmpGEImpl_u32_u32(AllocationTraceNode::allocation_count(node), 100);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_count() >= 100u");
    let _cmp = CmpGEImpl_u32_u32(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
    );
    rt::check!(_cmp, V8_Fatal, c"node->allocation_size() >= 4 * node->allocation_count()");
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_TrackHeapAllocationsWithoutInlining: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TrackHeapAllocationsWithoutInlining() {
    CcTest::ctor(
        register_test_TrackHeapAllocationsWithoutInlining.p(),
        Some(TestTrackHeapAllocationsWithoutInlining),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackHeapAllocationsWithoutInlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TrackHeapAllocationsWithoutInlining.p());
}

pub static inline_heap_allocation_source: rt::Global<*const i8> = rt::Global::new(c"function f_0(x) {\n  return f_1(x+1);\n}\n%NeverOptimizeFunction(f_0);\nfunction f_1(x) {\n  return new f_2(x+1);\n}\n%NeverOptimizeFunction(f_1);\nfunction f_2(x) {\n  this.foo = x;\n}\nvar instances = [];\nfunction start() {\n  instances.push(f_0(0));\n}\n\nfor (var i = 0; i < 100; i++) start();\n".as_ptr());

pub unsafe fn TestTrackBumpPointerAllocations() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let mut names: [*const i8; 4] = [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0".as_ptr(), c"f_1".as_ptr()];
    // First check that normally all allocations are recorded.
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    CompileRun(*inline_heap_allocation_source.p());
    let tracker = crate::src::profiler::heap_profiler::HeapProfiler::allocation_tracker(
        heap_profiler as *const crate::src::profiler::heap_profiler::HeapProfiler,
    );
    rt::check!(!tracker.is_null(), V8_Fatal, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::Print(AllocationTracker::trace_tree(tracker), tracker);
    let node = FindNode(tracker, ArrayVector_const_i8_ptr_4(&raw mut names));
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let _cmp = CmpGEImpl_u32_u32(AllocationTraceNode::allocation_count(node), 100);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_count() >= 100u");
    let _cmp = CmpGEImpl_u32_u32(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
    );
    rt::check!(_cmp, V8_Fatal, c"node->allocation_size() >= 4 * node->allocation_count()");
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    rt::check!(
        FlagValues::single_generation.to_bool() || !Heap::IsInlineAllocationEnabled(CcTest::heap()),
        V8_Fatal,
        c"i::v8_flags.single_generation || !CcTest::heap()->IsInlineAllocationEnabled()"
    );
    Heap::EnableInlineAllocation(CcTest::heap());
    CompileRun(*inline_heap_allocation_source.p());
    let tracker = crate::src::profiler::heap_profiler::HeapProfiler::allocation_tracker(
        heap_profiler as *const crate::src::profiler::heap_profiler::HeapProfiler,
    );
    rt::check!(!tracker.is_null(), V8_Fatal, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::Print(AllocationTracker::trace_tree(tracker), tracker);
    let node = FindNode(tracker, ArrayVector_const_i8_ptr_4(&raw mut names));
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let _cmp = CmpLTImpl_u32_u32(AllocationTraceNode::allocation_count(node), 100);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_count() < 100u");
    Heap::DisableInlineAllocation(CcTest::heap());
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_TrackBumpPointerAllocations: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TrackBumpPointerAllocations() {
    CcTest::ctor(
        register_test_TrackBumpPointerAllocations.p(),
        Some(TestTrackBumpPointerAllocations),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackBumpPointerAllocations".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TrackBumpPointerAllocations.p());
}

pub unsafe fn TestTrackV8ApiAllocation() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let mut names: [*const i8; 1] = [c"(V8 API)".as_ptr()];
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    let o1 = Object::New(LocalContext::isolate(&raw const env));
    Object::Clone_(Local_Object::op_arrow(&raw const o1));
    let tracker = crate::src::profiler::heap_profiler::HeapProfiler::allocation_tracker(
        heap_profiler as *const crate::src::profiler::heap_profiler::HeapProfiler,
    );
    rt::check!(!tracker.is_null(), V8_Fatal, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::Print(AllocationTracker::trace_tree(tracker), tracker);
    let node = FindNode(tracker, ArrayVector_const_i8_ptr_1(&raw mut names));
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    let _cmp = CmpGEImpl_u32_u32(AllocationTraceNode::allocation_count(node), 2);
    rt::check!(_cmp, V8_Fatal, c"node->allocation_count() >= 2u");
    let _cmp = CmpGEImpl_u32_u32(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
    );
    rt::check!(_cmp, V8_Fatal, c"node->allocation_size() >= 4 * node->allocation_count()");
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_TrackV8ApiAllocation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TrackV8ApiAllocation() {
    CcTest::ctor(
        register_test_TrackV8ApiAllocation.p(),
        Some(TestTrackV8ApiAllocation),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackV8ApiAllocation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_TrackV8ApiAllocation.p());
}

pub unsafe fn TestArrayBufferAndArrayBufferView() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"arr1 = new Uint32Array(100);\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let arr1_obj = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"arr1".as_ptr(),
    );
    rt::check!(!arr1_obj.is_null(), V8_Fatal, c"arr1_obj");
    let arr1_buffer = GetProperty(
        LocalContext::isolate(&raw const env),
        arr1_obj,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"buffer".as_ptr(),
    );
    rt::check!(!arr1_buffer.is_null(), V8_Fatal, c"arr1_buffer");
    let backing_store = GetProperty(
        LocalContext::isolate(&raw const env),
        arr1_buffer,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"backing_store".as_ptr(),
    );
    rt::check!(!backing_store.is_null(), V8_Fatal, c"backing_store");
    let _cmp = CmpEQImpl_i32_i32(400, HeapGraphNode::GetShallowSize(backing_store) as i32);
    rt::check!(_cmp, V8_Fatal, c"400 == static_cast<int>(backing_store->GetShallowSize())");
}

pub static register_test_ArrayBufferAndArrayBufferView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferAndArrayBufferView() {
    CcTest::ctor(
        register_test_ArrayBufferAndArrayBufferView.p(),
        Some(TestArrayBufferAndArrayBufferView),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ArrayBufferAndArrayBufferView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferAndArrayBufferView.p());
}

pub unsafe fn GetRetainersCount(snapshot: *const HeapSnapshot, node: *const HeapGraphNode) -> i32 {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let l = HeapSnapshot::GetNodesCount(snapshot);
    while i < l {
        let parent = HeapSnapshot::GetNode(snapshot, i);
        let mut j: i32 = 0;
        let l2 = HeapGraphNode::GetChildrenCount(parent);
        while j < l2 {
            if crate::include::v8_profiler::HeapGraphEdge::GetToNode(HeapGraphNode::GetChild(parent, j)) == node {
                count = count.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    count
}

pub unsafe fn TestArrayBufferSharedBackingStore() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let ab = ArrayBuffer::New_usize(isolate, 1024, backing_store_initialization_mode::kZeroInitialized);
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == static_cast<int>(ab->ByteLength())");
    let mut backing_store =
        ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase);
    let _backing_store = rt::guard(&raw mut backing_store);
    let _cmp = CmpEQImpl_i32_i32(1024, BackingStore::ByteLength(backing_store.op_arrow()) as i32);
    rt::check!(_cmp, V8_Fatal, c"1024 == static_cast<int>(backing_store->ByteLength())");
    let data = BackingStore::Data(backing_store.op_arrow());
    rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
    let ab2 = ArrayBuffer::New(
        isolate,
        __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(backing_store),
    );
    Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"ab1".as_ptr())),
        Local_Value::new_ArrayBuffer(ab),
    ));
    Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
        LocalContext::local(&raw const env),
        Local_Value::new_String_(v8_str(c"ab2".as_ptr())),
        Local_Value::new_ArrayBuffer(ab2),
    ));
    let result = CompileRun(c"ab2.byteLength".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == result->Int32Value(env.local()).FromJust()");
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let ab1_node = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"ab1".as_ptr(),
    );
    rt::check!(!ab1_node.is_null(), V8_Fatal, c"ab1_node");
    let ab1_data = GetProperty(
        LocalContext::isolate(&raw const env),
        ab1_node,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"backing_store".as_ptr(),
    );
    rt::check!(!ab1_data.is_null(), V8_Fatal, c"ab1_data");
    let ab2_node = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"ab2".as_ptr(),
    );
    rt::check!(!ab2_node.is_null(), V8_Fatal, c"ab2_node");
    let ab2_data = GetProperty(
        LocalContext::isolate(&raw const env),
        ab2_node,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"backing_store".as_ptr(),
    );
    rt::check!(!ab2_data.is_null(), V8_Fatal, c"ab2_data");
    let _cmp = CmpEQImpl_4d6a(ab1_data, ab2_data);
    rt::check!(_cmp, V8_Fatal, c"ab1_data == ab2_data");
    let _cmp = CmpEQImpl_i32_i32(2, GetRetainersCount(snapshot, ab1_data));
    rt::check!(_cmp, V8_Fatal, c"2 == GetRetainersCount(snapshot, ab1_data)");
}

pub static register_test_ArrayBufferSharedBackingStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferSharedBackingStore() {
    CcTest::ctor(
        register_test_ArrayBufferSharedBackingStore.p(),
        Some(TestArrayBufferSharedBackingStore),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ArrayBufferSharedBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferSharedBackingStore.p());
}

pub unsafe fn TestWeakContainers() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    if !crate::src::execution::isolate::Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function foo(a) { return a.x; }\nobj = {x : 123};\n%PrepareFunctionForOptimization(foo);foo(obj);\nfoo(obj);\n%OptimizeFunctionOnNextCall(foo);\nfoo(obj);\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let obj = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"obj".as_ptr(),
    );
    rt::check!(!obj.is_null(), V8_Fatal, c"obj");
    let map = GetProperty(
        LocalContext::isolate(&raw const env),
        obj,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"map".as_ptr(),
    );
    rt::check!(!map.is_null(), V8_Fatal, c"map");
    let dependent_code = GetProperty(
        LocalContext::isolate(&raw const env),
        map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"dependent_code".as_ptr(),
    );
    if dependent_code.is_null() {
        return;
    }
    let count = HeapGraphNode::GetChildrenCount(dependent_code);
    let _cmp = CmpNEImpl_i32_i32(0, count);
    rt::check!(_cmp, V8_Fatal, c"0 != count");
    for i in 0..count {
        let prop = HeapGraphNode::GetChild(dependent_code, i);
        rt::check!(
            crate::include::v8_profiler::HeapGraphEdge::GetType(prop) as i32
                == crate::include::v8_profiler::HeapGraphEdge::kInternal as i32
                || crate::include::v8_profiler::HeapGraphEdge::GetType(prop) as i32
                    == crate::include::v8_profiler::HeapGraphEdge::kWeak as i32,
            V8_Fatal,
            c"prop->GetType() == v8::HeapGraphEdge::kInternal || prop->GetType() == v8::HeapGraphEdge::kWeak"
        );
    }
}

pub static register_test_WeakContainers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WeakContainers() {
    CcTest::ctor(
        register_test_WeakContainers.p(),
        Some(TestWeakContainers),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"WeakContainers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WeakContainers.p());
}

pub unsafe fn TestJSPromise() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function A() {}\nfunction B() {}\nresolved = Promise.resolve(new A());\nrejected = Promise.reject(new B());\npending = new Promise(() => 0);\nchained = pending.then(A, B);\n".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let resolved = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"resolved".as_ptr(),
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            resolved,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"reactions_or_result".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), resolved, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let rejected = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"rejected".as_ptr(),
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            rejected,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"reactions_or_result".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), rejected, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let pending = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"pending".as_ptr(),
    );
    rt::check!(
        !GetProperty(
            LocalContext::isolate(&raw const env),
            pending,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"reactions_or_result".as_ptr()
        )
        .is_null(),
        V8_Fatal,
        c"GetProperty(env.isolate(), pending, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let objectNames: [*const i8; 4] =
        [c"resolved".as_ptr(), c"rejected".as_ptr(), c"pending".as_ptr(), c"chained".as_ptr()];
    for objectName in rt::values_in(&raw const objectNames) {
        let promise = GetProperty(
            LocalContext::isolate(&raw const env),
            global,
            crate::include::v8_profiler::HeapGraphEdge::kProperty,
            objectName,
        );
        EnsureNoUninstrumentedInternals(LocalContext::isolate(&raw const env), promise);
    }
}

pub static register_test_JSPromise: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JSPromise() {
    CcTest::ctor(
        register_test_JSPromise.p(),
        Some(TestJSPromise),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"JSPromise".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_JSPromise.p());
}

pub unsafe fn TestHeapSnapshotScriptContext() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"class Foo{}; const foo = new Foo();".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let global_map = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"map".as_ptr(),
    );
    let map_map = GetProperty(
        LocalContext::isolate(&raw const env),
        global_map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"map".as_ptr(),
    );
    let native_context = GetProperty(
        LocalContext::isolate(&raw const env),
        map_map,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"native_context".as_ptr(),
    );
    let script_context_table = GetProperty(
        LocalContext::isolate(&raw const env),
        native_context,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"script_context_table".as_ptr(),
    );
    rt::check!(!script_context_table.is_null(), V8_Fatal, c"script_context_table");
    let mut found_foo: bool = false;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(script_context_table);
    while i < count {
        let context =
            crate::include::v8_profiler::HeapGraphEdge::GetToNode(HeapGraphNode::GetChild(script_context_table, i));
        let foo = GetProperty(
            LocalContext::isolate(&raw const env),
            context,
            crate::include::v8_profiler::HeapGraphEdge::kContextVariable,
            c"foo".as_ptr(),
        );
        if !foo.is_null() {
            found_foo = true;
        }
        i = i.wrapping_add(1);
    }
    rt::check!(found_foo, V8_Fatal, c"found_foo");
}

pub static register_test_HeapSnapshotScriptContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotScriptContext() {
    CcTest::ctor(
        register_test_HeapSnapshotScriptContext.p(),
        Some(TestHeapSnapshotScriptContext),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotScriptContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotScriptContext.p());
}

pub unsafe fn TestHeapSnapshotScriptSourceUrl() {
    // The source_url node of a script is named by the source URL, even if it is
    // long enough to be a sliced string. DevTools relies on this.
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"eval('globalThis.f = function f() {};\\n//# sourceURL=inside-direct-eval.js');".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let f = GetProperty(
        LocalContext::isolate(&raw const env),
        global,
        crate::include::v8_profiler::HeapGraphEdge::kProperty,
        c"f".as_ptr(),
    );
    rt::check!(!f.is_null(), V8_Fatal, c"f");
    let shared = GetProperty(
        LocalContext::isolate(&raw const env),
        f,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"shared".as_ptr(),
    );
    rt::check!(!shared.is_null(), V8_Fatal, c"shared");
    let script = GetProperty(
        LocalContext::isolate(&raw const env),
        shared,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"script".as_ptr(),
    );
    rt::check!(!script.is_null(), V8_Fatal, c"script");
    let source_url = GetProperty(
        LocalContext::isolate(&raw const env),
        script,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"source_url".as_ptr(),
    );
    rt::check!(!source_url.is_null(), V8_Fatal, c"source_url");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_fb568(HeapGraphNode::kString, HeapGraphNode::GetType(source_url));
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphNode::kString == source_url->GetType()");
    let mut name = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut name,
        LocalContext::isolate(&raw const env),
        Local_Value::new_String_(HeapGraphNode::GetName(source_url)),
    );
    let _name = rt::guard(&raw mut name);
    let _cmp =
        CmpEQImpl_i32_i32(0, strcmp(c"inside-direct-eval.js".as_ptr(), String__Utf8Value::op_deref(&raw mut name)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"inside-direct-eval.js\", *name)");
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
}

pub static register_test_HeapSnapshotScriptSourceUrl: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotScriptSourceUrl() {
    CcTest::ctor(
        register_test_HeapSnapshotScriptSourceUrl.p(),
        Some(TestHeapSnapshotScriptSourceUrl),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotScriptSourceUrl".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotScriptSourceUrl.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNode {
    pub base: EmbedderGraph_Node,
    pub name_: *const i8,
    pub size_: usize,
    pub wrapper_node_: *mut EmbedderGraph_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNode_vtable {
    pub destroy: unsafe fn(*mut EmbedderNode),
    pub delete: unsafe fn(*mut EmbedderNode),
    pub Name: unsafe fn(*mut EmbedderNode) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderNode) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderNode) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderNode) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderNode) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderNode) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderNode) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderNode) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderNode) -> *const rt::c_void,
}

pub static EmbedderNode_VTABLE: rt::Const<(rt::VTable<EmbedderNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderNode_vtable {
        destroy: EmbedderNode::dtor,
        delete: |p0| unsafe {
            EmbedderNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Name: EmbedderNode::Name,
        SizeInBytes: EmbedderNode::SizeInBytes,
        WrapperNode: EmbedderNode::WrapperNode,
        IsRootNode: |p0| unsafe { EmbedderGraph_Node::IsRootNode(p0 as *mut EmbedderGraph_Node) },
        IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
        NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
        GetNativeObject: |p0| unsafe { EmbedderGraph_Node::GetNativeObject(p0 as *mut EmbedderGraph_Node) },
        GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
        GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
    },
},));

impl EmbedderNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderGraph_Node::dtor(this as *mut EmbedderGraph_Node); }

    #[inline]
    pub unsafe fn new(name: *const i8, size: usize, wrapper_node: *mut EmbedderGraph_Node) -> Self {
        let mut this = Self { base: EmbedderGraph_Node::new(), name_: name, size_: size, wrapper_node_: wrapper_node };
        this.base.vptr = &raw const EmbedderNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // Graph::Node overrides.
    #[inline]
    pub unsafe fn Name(this: *mut Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn SizeInBytes(this: *mut Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn WrapperNode(this: *mut Self) -> *mut EmbedderGraph_Node { (*this).wrapper_node_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootNode {
    pub base: EmbedderNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootNode_vtable {
    pub destroy: unsafe fn(*mut EmbedderRootNode),
    pub delete: unsafe fn(*mut EmbedderRootNode),
    pub Name: unsafe fn(*mut EmbedderRootNode) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderRootNode) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderRootNode) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderRootNode) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderRootNode) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderRootNode) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderRootNode) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderRootNode) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderRootNode) -> *const rt::c_void,
}

pub static EmbedderRootNode_VTABLE: rt::Const<(rt::VTable<EmbedderRootNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootNode_vtable {
        destroy: EmbedderRootNode::dtor,
        delete: |p0| unsafe {
            EmbedderRootNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Name: |p0| unsafe { EmbedderNode::Name(p0 as *mut EmbedderNode) },
        SizeInBytes: |p0| unsafe { EmbedderNode::SizeInBytes(p0 as *mut EmbedderNode) },
        WrapperNode: |p0| unsafe { EmbedderNode::WrapperNode(p0 as *mut EmbedderNode) },
        IsRootNode: EmbedderRootNode::IsRootNode,
        IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
        NamePrefix: |p0| unsafe { EmbedderGraph_Node::NamePrefix(p0 as *mut EmbedderGraph_Node) },
        GetNativeObject: |p0| unsafe { EmbedderGraph_Node::GetNativeObject(p0 as *mut EmbedderGraph_Node) },
        GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
        GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
    },
},));

impl EmbedderRootNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderNode::dtor(this as *mut EmbedderNode); }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self { base: EmbedderNode::new(name, 0, std::ptr::null_mut::<EmbedderGraph_Node>()) };
        this.base.base.vptr = &raw const EmbedderRootNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // Graph::Node override.
    #[inline]
    pub unsafe fn IsRootNode(this: *mut Self) -> bool { true }
}

// Used to pass the global object to the BuildEmbedderGraph callback.
// Otherwise, the callback has to iterate the global handles to find the
// global object.
pub static global_object_pointer: rt::Global<*mut Local_Value> = rt::Global::zeroed();

pub unsafe fn BuildEmbedderGraph(v8_isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
    let global_node: *mut EmbedderGraph_Node =
        EmbedderGraphImpl::V8Node_Local_Value_ref(graph as *mut EmbedderGraphImpl, *global_object_pointer.p());
    let embedder_node_A: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeA".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_node_B: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeB".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_node_C: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeC".as_ptr(), 30, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_root: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<EmbedderRootNode>()) as *mut EmbedderRootNode,
                EmbedderRootNode::new(c"EmbedderRoot".as_ptr()),
            ))
            .base
            .base,
        ),
    );
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, global_node, embedder_node_A, std::ptr::null::<i8>());
    EmbedderGraphImpl::AddEdge(
        graph as *mut EmbedderGraphImpl,
        embedder_node_A,
        embedder_node_B,
        std::ptr::null::<i8>(),
    );
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, embedder_root, embedder_node_C, std::ptr::null::<i8>());
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, embedder_node_C, global_node, std::ptr::null::<i8>());
}

pub unsafe fn CheckEmbedderGraphSnapshot(isolate: *mut Isolate, snapshot: *const HeapSnapshot) {
    let global = GetGlobalObject(snapshot, true);
    let embedder_node_A = GetChildByName(global, c"EmbedderNodeA".as_ptr());
    let _cmp = CmpEQImpl_i32_usize(10, GetSize(embedder_node_A));
    rt::check!(_cmp, V8_Fatal, c"10 == GetSize(embedder_node_A)");
    let embedder_node_B = GetChildByName(embedder_node_A, c"EmbedderNodeB".as_ptr());
    let _cmp = CmpEQImpl_i32_usize(20, GetSize(embedder_node_B));
    rt::check!(_cmp, V8_Fatal, c"20 == GetSize(embedder_node_B)");
    let gc_roots = GetRootChild(snapshot, c"(GC roots)".as_ptr());
    rt::check!(!gc_roots.is_null(), V8_Fatal, c"gc_roots");
    let embedder_root = GetChildByName(gc_roots, c"EmbedderRoot".as_ptr());
    rt::check!(!embedder_root.is_null(), V8_Fatal, c"embedder_root");
    let embedder_node_C = GetChildByName(embedder_root, c"EmbedderNodeC".as_ptr());
    let _cmp = CmpEQImpl_i32_usize(30, GetSize(embedder_node_C));
    rt::check!(_cmp, V8_Fatal, c"30 == GetSize(embedder_node_C)");
    let global_reference = GetChildByName(embedder_node_C, c"Object [JSGlobalObject]".as_ptr());
    rt::check!(!global_reference.is_null(), V8_Fatal, c"global_reference");
}

pub unsafe fn TestEmbedderGraph() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).heap_profiler_use_embedder_graph, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    let mut global_object =
        Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSObject(DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(NativeContext::global_object(
                crate::src::objects::contexts::Context::native_context(
                    crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
                )
                .op_arrow(),
            )),
            isolate,
        )));
    *global_object_pointer.p() = &raw mut global_object;
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraph),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    CheckEmbedderGraphSnapshot(LocalContext::isolate(&raw const env), snapshot);
    *global_object_pointer.p() = std::ptr::null_mut::<Local_Value>();
}

pub static register_test_EmbedderGraph: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderGraph() {
    CcTest::ctor(
        register_test_EmbedderGraph.p(),
        Some(TestEmbedderGraph),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraph".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_EmbedderGraph.p());
}

pub unsafe fn BuildEmbedderGraphWithNamedEdges(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let global_node: *mut EmbedderGraph_Node =
        EmbedderGraphImpl::V8Node_Local_Value_ref(graph as *mut EmbedderGraphImpl, *global_object_pointer.p());
    let embedder_node_A: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeA".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_node_B: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeB".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_node_C: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeC".as_ptr(), 30, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, global_node, embedder_node_A, c"global_to_a".as_ptr());
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, embedder_node_A, embedder_node_B, c"a_to_b".as_ptr());
    EmbedderGraphImpl::AddEdge(
        graph as *mut EmbedderGraphImpl,
        embedder_node_B,
        embedder_node_C,
        std::ptr::null::<i8>(),
    );
}

pub unsafe fn CheckEmbedderGraphWithNamedEdges(isolate: *mut Isolate, snapshot: *const HeapSnapshot) {
    let global = GetGlobalObject(snapshot, true);
    let global_to_a = GetEdgeByChildName(global, c"EmbedderNodeA".as_ptr());
    rt::check!(!global_to_a.is_null(), V8_Fatal, c"global_to_a");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_250f3(
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        crate::include::v8_profiler::HeapGraphEdge::GetType(global_to_a),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphEdge::kInternal == global_to_a->GetType()");
    rt::check!(
        Value::IsString(Local_Value::op_arrow(&crate::include::v8_profiler::HeapGraphEdge::GetName(global_to_a))),
        V8_Fatal,
        c"global_to_a->GetName()->IsString()"
    );
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"global_to_a".as_ptr(), GetName(global_to_a)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"global_to_a\", GetName(global_to_a))");
    let embedder_node_A = crate::include::v8_profiler::HeapGraphEdge::GetToNode(global_to_a);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"EmbedderNodeA".as_ptr(), GetName_HeapGraphNode_ptr(embedder_node_A)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"EmbedderNodeA\", GetName(embedder_node_A))");
    let _cmp = CmpEQImpl_i32_usize(10, GetSize(embedder_node_A));
    rt::check!(_cmp, V8_Fatal, c"10 == GetSize(embedder_node_A)");
    let a_to_b = GetEdgeByChildName(embedder_node_A, c"EmbedderNodeB".as_ptr());
    rt::check!(!a_to_b.is_null(), V8_Fatal, c"a_to_b");
    rt::check!(
        Value::IsString(Local_Value::op_arrow(&crate::include::v8_profiler::HeapGraphEdge::GetName(a_to_b))),
        V8_Fatal,
        c"a_to_b->GetName()->IsString()"
    );
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"a_to_b".as_ptr(), GetName(a_to_b)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"a_to_b\", GetName(a_to_b))");
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_250f3(
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        crate::include::v8_profiler::HeapGraphEdge::GetType(a_to_b),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphEdge::kInternal == a_to_b->GetType()");
    let embedder_node_B = crate::include::v8_profiler::HeapGraphEdge::GetToNode(a_to_b);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"EmbedderNodeB".as_ptr(), GetName_HeapGraphNode_ptr(embedder_node_B)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"EmbedderNodeB\", GetName(embedder_node_B))");
    let _cmp = CmpEQImpl_i32_usize(20, GetSize(embedder_node_B));
    rt::check!(_cmp, V8_Fatal, c"20 == GetSize(embedder_node_B)");
    let b_to_c = GetEdgeByChildName(embedder_node_B, c"EmbedderNodeC".as_ptr());
    rt::check!(!b_to_c.is_null(), V8_Fatal, c"b_to_c");
    rt::check!(
        Value::IsNumber(Local_Value::op_arrow(&crate::include::v8_profiler::HeapGraphEdge::GetName(b_to_c))),
        V8_Fatal,
        c"b_to_c->GetName()->IsNumber()"
    );
    let _cmp = base_CmpEQImpl_Type_Type_Type_Type_424_250f3(
        crate::include::v8_profiler::HeapGraphEdge::kElement,
        crate::include::v8_profiler::HeapGraphEdge::GetType(b_to_c),
    );
    rt::check!(_cmp, V8_Fatal, c"v8::HeapGraphEdge::kElement == b_to_c->GetType()");
    let embedder_node_C = crate::include::v8_profiler::HeapGraphEdge::GetToNode(b_to_c);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"EmbedderNodeC".as_ptr(), GetName_HeapGraphNode_ptr(embedder_node_C)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"EmbedderNodeC\", GetName(embedder_node_C))");
    let _cmp = CmpEQImpl_i32_usize(30, GetSize(embedder_node_C));
    rt::check!(_cmp, V8_Fatal, c"30 == GetSize(embedder_node_C)");
}

pub unsafe fn TestEmbedderGraphWithNamedEdges() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).heap_profiler_use_embedder_graph, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    let mut global_object =
        Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSObject(DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(NativeContext::global_object(
                crate::src::objects::contexts::Context::native_context(
                    crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
                )
                .op_arrow(),
            )),
            isolate,
        )));
    *global_object_pointer.p() = &raw mut global_object;
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraphWithNamedEdges),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    CheckEmbedderGraphWithNamedEdges(LocalContext::isolate(&raw const env), snapshot);
    *global_object_pointer.p() = std::ptr::null_mut::<Local_Value>();
}

pub static register_test_EmbedderGraphWithNamedEdges: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderGraphWithNamedEdges() {
    CcTest::ctor(
        register_test_EmbedderGraphWithNamedEdges.p(),
        Some(TestEmbedderGraphWithNamedEdges),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphWithNamedEdges".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_EmbedderGraphWithNamedEdges.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingContext {
    pub counter: i32,
}

impl GraphBuildingContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { counter: 0 } }
}

pub unsafe fn CheckEmbedderGraphSnapshotWithContext(
    isolate: *mut Isolate,
    snapshot: *const HeapSnapshot,
    context: *const GraphBuildingContext,
) {
    let global = GetGlobalObject(snapshot, true);
    let _cmp = CmpGEImpl_i32_i32((*context).counter, 1);
    rt::check!(_cmp, V8_Fatal, c"context->counter >= 1");
    let _cmp = CmpLEImpl_i32_i32((*context).counter, 2);
    rt::check!(_cmp, V8_Fatal, c"context->counter <= 2");
    let embedder_node_A = GetChildByName(global, c"EmbedderNodeA".as_ptr());
    let _cmp = CmpEQImpl_i32_usize(10, GetSize(embedder_node_A));
    rt::check!(_cmp, V8_Fatal, c"10 == GetSize(embedder_node_A)");
    let embedder_node_B = GetChildByName(global, c"EmbedderNodeB".as_ptr());
    if (*context).counter == 2 {
        rt::check!(!embedder_node_B.is_null(), V8_Fatal, c"(embedder_node_B) != nullptr");
        let _cmp = CmpEQImpl_i32_usize(20, GetSize(embedder_node_B));
        rt::check!(_cmp, V8_Fatal, c"20 == GetSize(embedder_node_B)");
    } else {
        rt::check!(embedder_node_B.is_null(), V8_Fatal, c"(embedder_node_B) == nullptr");
    }
}

pub unsafe fn BuildEmbedderGraphWithContext(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let context = data as *mut GraphBuildingContext;
    let global_node: *mut EmbedderGraph_Node =
        EmbedderGraphImpl::V8Node_Local_Value_ref(graph as *mut EmbedderGraphImpl, *global_object_pointer.p());
    let _cmp = CmpGEImpl_i32_i32((*context).counter, 0);
    rt::check!(_cmp, V8_Fatal, c"context->counter >= 0");
    let _cmp = CmpLEImpl_i32_i32((*context).counter, 1);
    rt::check!(_cmp, V8_Fatal, c"context->counter <= 1");
    let v_1 = (*context).counter;
    (*context).counter = v_1.wrapping_add(1);
    match v_1 {
        0 => {
            let embedder_node_A: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
                graph as *mut EmbedderGraphImpl,
                unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
                    EmbedderNode::new(c"EmbedderNodeA".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraph_Node>()),
                ) as *mut EmbedderGraph_Node),
            );
            EmbedderGraphImpl::AddEdge(
                graph as *mut EmbedderGraphImpl,
                global_node,
                embedder_node_A,
                std::ptr::null::<i8>(),
            );
        }
        1 => {
            let embedder_node_B: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
                graph as *mut EmbedderGraphImpl,
                unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
                    rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
                    EmbedderNode::new(c"EmbedderNodeB".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraph_Node>()),
                ) as *mut EmbedderGraph_Node),
            );
            EmbedderGraphImpl::AddEdge(
                graph as *mut EmbedderGraphImpl,
                global_node,
                embedder_node_B,
                std::ptr::null::<i8>(),
            );
        }
        _ => {}
    }
}

pub unsafe fn TestEmbedderGraphMultipleCallbacks() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).heap_profiler_use_embedder_graph, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    let mut global_object =
        Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSObject(DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(NativeContext::global_object(
                crate::src::objects::contexts::Context::native_context(
                    crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
                )
                .op_arrow(),
            )),
            isolate,
        )));
    *global_object_pointer.p() = &raw mut global_object;
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let mut context = GraphBuildingContext::new();
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraphWithContext),
        &raw mut context as *mut rt::c_void,
    );
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraphWithContext),
        &raw mut context as *mut rt::c_void,
    );
    let mut snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    let _cmp = CmpEQImpl_i32_i32(context.counter, 2);
    rt::check!(_cmp, V8_Fatal, c"context.counter == 2");
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    CheckEmbedderGraphSnapshotWithContext(LocalContext::isolate(&raw const env), snapshot, &raw const context);
    HeapProfiler::RemoveBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraphWithContext),
        &raw mut context as *mut rt::c_void,
    );
    context.counter = 0;
    snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    let _cmp = CmpEQImpl_i32_i32(context.counter, 1);
    rt::check!(_cmp, V8_Fatal, c"context.counter == 1");
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    CheckEmbedderGraphSnapshotWithContext(LocalContext::isolate(&raw const env), snapshot, &raw const context);
    *global_object_pointer.p() = std::ptr::null_mut::<Local_Value>();
}

pub static register_test_EmbedderGraphMultipleCallbacks: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderGraphMultipleCallbacks() {
    CcTest::ctor(
        register_test_EmbedderGraphMultipleCallbacks.p(),
        Some(TestEmbedderGraphMultipleCallbacks),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphMultipleCallbacks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_EmbedderGraphMultipleCallbacks.p());
}

pub unsafe fn TestStrongHandleAnnotation() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let mut handle1 = Persistent_Object::new();
    let _handle1 = rt::guard(&raw mut handle1);
    let mut handle2 = Persistent_Object::new();
    let _handle2 = rt::guard(&raw mut handle2);
    PersistentBase_Object::Reset_Object(
        &raw mut handle1.base,
        LocalContext::isolate(&raw const env),
        &Object::New(LocalContext::isolate(&raw const env)),
    );
    PersistentBase_Object::Reset_Object(
        &raw mut handle2.base,
        LocalContext::isolate(&raw const env),
        &Object::New(LocalContext::isolate(&raw const env)),
    );
    PersistentBase_Object::AnnotateStrongRetainer(&raw mut handle1.base, c"my_label".as_ptr());
    PersistentBase_Object::AnnotateStrongRetainer(&raw mut handle2.base, c"my_label".as_ptr());
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    let gc_roots = GetRootChild(snapshot, c"(GC roots)".as_ptr());
    rt::check!(!gc_roots.is_null(), V8_Fatal, c"gc_roots");
    let global_handles = GetChildByName(gc_roots, c"(Global handles)".as_ptr());
    rt::check!(!global_handles.is_null(), V8_Fatal, c"global_handles");
    let mut found: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::GetChildrenCount(global_handles);
    while i < count {
        {
            let edge = HeapGraphNode::GetChild(global_handles, i);
            let mut edge_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut edge_name,
                CcTest::isolate(),
                crate::include::v8_profiler::HeapGraphEdge::GetName(edge),
            );
            let _edge_name = rt::guard(&raw mut edge_name);
            if EndsWith(String__Utf8Value::op_deref(&raw mut edge_name), c"my_label".as_ptr()) {
                found = found.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    let _cmp = CmpEQImpl_i32_i32(2, found);
    rt::check!(_cmp, V8_Fatal, c"2 == found");
}

pub static register_test_StrongHandleAnnotation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StrongHandleAnnotation() {
    CcTest::ctor(
        register_test_StrongHandleAnnotation.p(),
        Some(TestStrongHandleAnnotation),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"StrongHandleAnnotation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_StrongHandleAnnotation.p());
}

pub unsafe fn BuildEmbedderGraphWithWrapperNode(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let global_node: *mut EmbedderGraph_Node =
        EmbedderGraphImpl::V8Node_Local_Value_ref(graph as *mut EmbedderGraphImpl, *global_object_pointer.p());
    let wrapper_node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"WrapperNode / TAG".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNode".as_ptr(), 10, wrapper_node),
        ) as *mut EmbedderGraph_Node),
    );
    let other_node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"OtherNode".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, global_node, embedder_node, std::ptr::null::<i8>());
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, wrapper_node, other_node, std::ptr::null::<i8>());
    let wrapper_node2: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"WrapperNode2".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraph_Node>()),
        ) as *mut EmbedderGraph_Node),
    );
    let embedder_node2: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNode2".as_ptr(), 10, wrapper_node2),
        ) as *mut EmbedderGraph_Node),
    );
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, global_node, embedder_node2, std::ptr::null::<i8>());
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, embedder_node2, wrapper_node2, std::ptr::null::<i8>());
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, wrapper_node2, other_node, std::ptr::null::<i8>());
}

pub unsafe fn TestEmbedderGraphWithWrapperNode() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).heap_profiler_use_embedder_graph, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    let mut global_object =
        Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSObject(DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(NativeContext::global_object(
                crate::src::objects::contexts::Context::native_context(
                    crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
                )
                .op_arrow(),
            )),
            isolate,
        )));
    *global_object_pointer.p() = &raw mut global_object;
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraphWithWrapperNode),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let embedder_node = GetChildByName(global, c"EmbedderNode / TAG".as_ptr());
    let mut other_node = GetChildByName(embedder_node, c"OtherNode".as_ptr());
    rt::check!(!other_node.is_null(), V8_Fatal, c"other_node");
    let wrapper_node = GetChildByName(embedder_node, c"WrapperNode / TAG".as_ptr());
    rt::check!(wrapper_node.is_null(), V8_Fatal, c"!wrapper_node");
    let embedder_node2 = GetChildByName(global, c"EmbedderNode2".as_ptr());
    other_node = GetChildByName(embedder_node2, c"OtherNode".as_ptr());
    rt::check!(!other_node.is_null(), V8_Fatal, c"other_node");
    let wrapper_node2 = GetChildByName(embedder_node, c"WrapperNode2".as_ptr());
    rt::check!(wrapper_node2.is_null(), V8_Fatal, c"!wrapper_node2");
    *global_object_pointer.p() = std::ptr::null_mut::<Local_Value>();
}

pub static register_test_EmbedderGraphWithWrapperNode: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderGraphWithWrapperNode() {
    CcTest::ctor(
        register_test_EmbedderGraphWithWrapperNode.p(),
        Some(TestEmbedderGraphWithWrapperNode),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphWithWrapperNode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_EmbedderGraphWithWrapperNode.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeWithPrefix {
    pub base: EmbedderGraph_Node,
    pub prefix_: *const i8,
    pub name_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeWithPrefix_vtable {
    pub destroy: unsafe fn(*mut EmbedderNodeWithPrefix),
    pub delete: unsafe fn(*mut EmbedderNodeWithPrefix),
    pub Name: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderNodeWithPrefix) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderNodeWithPrefix) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderNodeWithPrefix) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderNodeWithPrefix) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderNodeWithPrefix) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderNodeWithPrefix) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const rt::c_void,
}

pub static EmbedderNodeWithPrefix_VTABLE: rt::Const<(rt::VTable<EmbedderNodeWithPrefix_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderNodeWithPrefix_vtable {
            destroy: EmbedderNodeWithPrefix::dtor,
            delete: |p0| unsafe {
                EmbedderNodeWithPrefix::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Name: EmbedderNodeWithPrefix::Name,
            SizeInBytes: EmbedderNodeWithPrefix::SizeInBytes,
            WrapperNode: |p0| unsafe { EmbedderGraph_Node::WrapperNode(p0 as *mut EmbedderGraph_Node) },
            IsRootNode: |p0| unsafe { EmbedderGraph_Node::IsRootNode(p0 as *mut EmbedderGraph_Node) },
            IsEmbedderNode: |p0| unsafe { EmbedderGraph_Node::IsEmbedderNode(p0 as *mut EmbedderGraph_Node) },
            NamePrefix: EmbedderNodeWithPrefix::NamePrefix,
            GetNativeObject: |p0| unsafe { EmbedderGraph_Node::GetNativeObject(p0 as *mut EmbedderGraph_Node) },
            GetDetachedness: |p0| unsafe { EmbedderGraph_Node::GetDetachedness(p0 as *mut EmbedderGraph_Node) },
            GetAddress: |p0| unsafe { EmbedderGraph_Node::GetAddress(p0 as *mut EmbedderGraph_Node) },
        },
    },));

impl EmbedderNodeWithPrefix {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmbedderGraph_Node::dtor(this as *mut EmbedderGraph_Node); }

    #[inline]
    pub unsafe fn new(prefix: *const i8, name: *const i8) -> Self {
        let mut this = Self { base: EmbedderGraph_Node::new(), prefix_: prefix, name_: name };
        this.base.vptr = &raw const EmbedderNodeWithPrefix_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // Graph::Node overrides.
    #[inline]
    pub unsafe fn Name(this: *mut Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn SizeInBytes(this: *mut Self) -> usize { 0 }

    #[inline]
    pub unsafe fn NamePrefix(this: *mut Self) -> *const i8 { (*this).prefix_ }
}

pub unsafe fn BuildEmbedderGraphWithPrefix(v8_isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
    let global_node: *mut EmbedderGraph_Node =
        EmbedderGraphImpl::V8Node_Local_Value_ref(graph as *mut EmbedderGraphImpl, *global_object_pointer.p());
    let node: *mut EmbedderGraph_Node = EmbedderGraphImpl::AddNode(
        graph as *mut EmbedderGraphImpl,
        unique_ptr_Node::new_default_delete_Node_0(rt::new_at(
            rt::operator_new(size_of::<EmbedderNodeWithPrefix>()) as *mut EmbedderNodeWithPrefix,
            EmbedderNodeWithPrefix::new(c"Detached".as_ptr(), c"Node".as_ptr()),
        ) as *mut EmbedderGraph_Node),
    );
    EmbedderGraphImpl::AddEdge(graph as *mut EmbedderGraphImpl, global_node, node, std::ptr::null::<i8>());
}

pub unsafe fn TestEmbedderGraphWithPrefix() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).heap_profiler_use_embedder_graph, true);
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let isolate = LocalContext::isolate(&raw const env) as *mut crate::src::execution::isolate::Isolate;
    let mut global_object =
        Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSObject(DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(NativeContext::global_object(
                crate::src::objects::contexts::Context::native_context(
                    crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
                )
                .op_arrow(),
            )),
            isolate,
        )));
    *global_object_pointer.p() = &raw mut global_object;
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::AddBuildEmbedderGraphCallback(
        heap_profiler,
        Some(BuildEmbedderGraphWithPrefix),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    let node = GetChildByName(global, c"Detached Node".as_ptr());
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    *global_object_pointer.p() = std::ptr::null_mut::<Local_Value>();
}

pub static register_test_EmbedderGraphWithPrefix: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderGraphWithPrefix() {
    CcTest::ctor(
        register_test_EmbedderGraphWithPrefix.p(),
        Some(TestEmbedderGraphWithPrefix),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphWithPrefix".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_EmbedderGraphWithPrefix.p());
}

#[inline]
pub unsafe fn ToAddress(n: i32) -> usize { n as usize }

pub unsafe fn TestAddressToTraceMap() {
    let mut map = rt::room!(AddressToTraceMap);
    AddressToTraceMap::ctor(&raw mut map);
    let _map = rt::guard(&raw mut map);
    let _cmp = CmpEQImpl_u32_u32(0, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(150)));
    rt::check!(_cmp, V8_Fatal, c"0u == map.GetTraceNodeId(ToAddress(150))");
    // [0x100, 0x200) -> 1
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x100), 0x100, 1);
    let _cmp = CmpEQImpl_u32_u32(0, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x50)));
    rt::check!(_cmp, V8_Fatal, c"0u == map.GetTraceNodeId(ToAddress(0x50))");
    let _cmp = CmpEQImpl_u32_u32(1, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x100)));
    rt::check!(_cmp, V8_Fatal, c"1u == map.GetTraceNodeId(ToAddress(0x100))");
    let _cmp = CmpEQImpl_u32_u32(1, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x150)));
    rt::check!(_cmp, V8_Fatal, c"1u == map.GetTraceNodeId(ToAddress(0x150))");
    let _cmp = CmpEQImpl_u32_u32(0, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x100 + 0x100)));
    rt::check!(_cmp, V8_Fatal, c"0u == map.GetTraceNodeId(ToAddress(0x100 + 0x100))");
    let _cmp = CmpEQImpl_u32_usize(1, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"1u == map.size()");
    // [0x100, 0x200) -> 1, [0x200, 0x300) -> 2
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x200), 0x100, 2);
    let _cmp = CmpEQImpl_u32_u32(2, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x2A0)));
    rt::check!(_cmp, V8_Fatal, c"2u == map.GetTraceNodeId(ToAddress(0x2A0))");
    let _cmp = CmpEQImpl_u32_usize(2, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"2u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x280) -> 3, [0x280, 0x300) -> 2
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x180), 0x100, 3);
    let _cmp = CmpEQImpl_u32_u32(1, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x17F)));
    rt::check!(_cmp, V8_Fatal, c"1u == map.GetTraceNodeId(ToAddress(0x17F))");
    let _cmp = CmpEQImpl_u32_u32(2, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x280)));
    rt::check!(_cmp, V8_Fatal, c"2u == map.GetTraceNodeId(ToAddress(0x280))");
    let _cmp = CmpEQImpl_u32_u32(3, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x180)));
    rt::check!(_cmp, V8_Fatal, c"3u == map.GetTraceNodeId(ToAddress(0x180))");
    let _cmp = CmpEQImpl_u32_usize(3, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"3u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x280) -> 3, [0x280, 0x300) -> 2,
    // [0x400, 0x500) -> 4
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x400), 0x100, 4);
    let _cmp = CmpEQImpl_u32_u32(1, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x17F)));
    rt::check!(_cmp, V8_Fatal, c"1u == map.GetTraceNodeId(ToAddress(0x17F))");
    let _cmp = CmpEQImpl_u32_u32(2, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x280)));
    rt::check!(_cmp, V8_Fatal, c"2u == map.GetTraceNodeId(ToAddress(0x280))");
    let _cmp = CmpEQImpl_u32_u32(3, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x180)));
    rt::check!(_cmp, V8_Fatal, c"3u == map.GetTraceNodeId(ToAddress(0x180))");
    let _cmp = CmpEQImpl_u32_u32(4, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x450)));
    rt::check!(_cmp, V8_Fatal, c"4u == map.GetTraceNodeId(ToAddress(0x450))");
    let _cmp = CmpEQImpl_u32_u32(0, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x500)));
    rt::check!(_cmp, V8_Fatal, c"0u == map.GetTraceNodeId(ToAddress(0x500))");
    let _cmp = CmpEQImpl_u32_u32(0, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x350)));
    rt::check!(_cmp, V8_Fatal, c"0u == map.GetTraceNodeId(ToAddress(0x350))");
    let _cmp = CmpEQImpl_u32_usize(4, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"4u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x200) -> 3, [0x200, 0x600) -> 5
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x200), 0x400, 5);
    let _cmp = CmpEQImpl_u32_u32(5, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x200)));
    rt::check!(_cmp, V8_Fatal, c"5u == map.GetTraceNodeId(ToAddress(0x200))");
    let _cmp = CmpEQImpl_u32_u32(5, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x400)));
    rt::check!(_cmp, V8_Fatal, c"5u == map.GetTraceNodeId(ToAddress(0x400))");
    let _cmp = CmpEQImpl_u32_usize(3, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"3u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x200) -> 7, [0x200, 0x600) ->5
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x180), 0x80, 6);
    AddressToTraceMap::AddRange(&raw mut map, ToAddress(0x180), 0x80, 7);
    let _cmp = CmpEQImpl_u32_u32(7, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x180)));
    rt::check!(_cmp, V8_Fatal, c"7u == map.GetTraceNodeId(ToAddress(0x180))");
    let _cmp = CmpEQImpl_u32_u32(5, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x200)));
    rt::check!(_cmp, V8_Fatal, c"5u == map.GetTraceNodeId(ToAddress(0x200))");
    let _cmp = CmpEQImpl_u32_usize(3, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"3u == map.size()");
    AddressToTraceMap::Clear(&raw mut map);
    let _cmp = CmpEQImpl_u32_usize(0, AddressToTraceMap::size(&raw mut map));
    rt::check!(_cmp, V8_Fatal, c"0u == map.size()");
    let _cmp = CmpEQImpl_u32_u32(0, AddressToTraceMap::GetTraceNodeId(&raw mut map, ToAddress(0x400)));
    rt::check!(_cmp, V8_Fatal, c"0u == map.GetTraceNodeId(ToAddress(0x400))");
}

pub static register_test_AddressToTraceMap: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AddressToTraceMap() {
    CcTest::ctor(
        register_test_AddressToTraceMap.p(),
        Some(TestAddressToTraceMap),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AddressToTraceMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AddressToTraceMap.p());
}

pub unsafe fn FindAllocationProfileNode(
    isolate: *mut Isolate,
    profile: *mut AllocationProfile,
    names: Vector_const_i8_ptr,
) -> *const AllocationProfile_Node {
    let mut node: *mut AllocationProfile_Node =
        crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetRootNode(
            profile as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
        );
    let mut i: i32 = 0;
    while !node.is_null() && i < names.length() {
        {
            let name = *names.op_index(i as usize);
            let mut children = rt::room!(__Cr_vector_Node_ptr_71f02);
            __Cr_vector_Node_ptr_71f02::ctor(&raw mut children, &raw const (*node).children);
            let _children = rt::guard(&raw mut children);
            node = std::ptr::null_mut::<AllocationProfile_Node>();
            for child in rt::values(
                __Cr_vector_Node_ptr_71f02::begin(&raw mut children).__i_,
                __Cr_vector_Node_ptr_71f02::end(&raw mut children).__i_,
            ) {
                let mut child_name = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(&raw mut child_name, isolate, Local_Value::new_String_((*child).name));
                let _child_name = rt::guard(&raw mut child_name);
                if strcmp(String__Utf8Value::op_deref(&raw mut child_name), name) == 0 {
                    node = child;
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    node
}

pub unsafe fn CheckNoZeroCountNodes(node: *mut AllocationProfile_Node) {
    let range_1: *mut vector_Allocation = &raw mut (*node).allocations;
    for alloc_ in rt::values(vector_Allocation::begin(range_1).__i_, vector_Allocation::end(range_1).__i_) {
        let _cmp = CmpGTImpl_u32_u32(alloc_.count, 0);
        rt::check!(_cmp, V8_Fatal, c"alloc.count > 0u");
    }
    let range_2: *mut __Cr_vector_Node_ptr_71f02 = &raw mut (*node).children;
    for child in
        rt::values(__Cr_vector_Node_ptr_71f02::begin(range_2).__i_, __Cr_vector_Node_ptr_71f02::end(range_2).__i_)
    {
        CheckNoZeroCountNodes(child);
    }
}

pub unsafe fn NumberOfAllocations(node: *const AllocationProfile_Node) -> i32 {
    let mut count: i32 = 0;
    let range_1: *const vector_Allocation = &raw const (*node).allocations;
    for allocation in
        rt::values(vector_Allocation::begin_const(range_1).__i_, vector_Allocation::end_const(range_1).__i_)
    {
        count = (count as u32).wrapping_add(allocation.count) as i32;
    }
    count
}

pub static simple_sampling_heap_profiler_script: rt::Global<*const i8> = rt::Global::new(c"var A = [];\nfunction bar(size) { return new Array(size); }\n%NeverOptimizeFunction(bar);\nvar foo = function() {\n  for (var i = 0; i < 2048; ++i) {\n    A[i] = bar(1024);\n  }\n}\nfoo();".as_ptr());

pub unsafe fn TestSamplingHeapProfiler() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    // Sample should be empty if requested before sampling has started.
    let mut profile = HeapProfiler::GetAllocationProfile(heap_profiler);
    rt::check!(profile.is_null(), V8_Fatal, c"(profile) == nullptr");
    {
        HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 1024, 16, HeapProfiler::kSamplingNoFlags, None);
        CompileRun(*simple_sampling_heap_profiler_script.p());
        let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
        let _profile = rt::guard(&raw mut profile);
        rt::check!(profile.to_bool(), V8_Fatal, c"profile");
        let mut names: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"foo".as_ptr(), c"bar".as_ptr()];
        let node_bar = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_3(&raw mut names),
        );
        rt::check!(!node_bar.is_null(), V8_Fatal, c"node_bar");
        HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    }
    // Samples should get cleared once sampling is stopped.
    let mut profile = HeapProfiler::GetAllocationProfile(heap_profiler);
    rt::check!(profile.is_null(), V8_Fatal, c"(profile) == nullptr");
    // A more complicated test cases with deeper call graph and dynamically
    // generated function names.
    {
        HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, HeapProfiler::kSamplingNoFlags, None);
        CompileRun(*record_trace_tree_source.p());
        let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
        let _profile_2 = rt::guard(&raw mut profile);
        rt::check!(profile.to_bool(), V8_Fatal, c"profile");
        let mut names1: [*const i8; 5] =
            [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0_0".as_ptr(), c"f_0_1".as_ptr(), c"f_0_2".as_ptr()];
        let node1 = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_5(&raw mut names1),
        );
        rt::check!(!node1.is_null(), V8_Fatal, c"node1");
        let mut names2: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"generateFunctions".as_ptr()];
        let node2 = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_2(&raw mut names2),
        );
        rt::check!(!node2.is_null(), V8_Fatal, c"node2");
        HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    }
    // A test case with scripts unloaded before profile gathered
    {
        HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, HeapProfiler::kSamplingNoFlags, None);
        CompileRun(c"for (var i = 0; i < 1024; i++) {\n  eval(\"new Array(100)\");\n}\n".as_ptr());
        InvokeMajorGC(CcTest::heap());
        let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
        let _profile_3 = rt::guard(&raw mut profile);
        rt::check!(profile.to_bool(), V8_Fatal, c"profile");
        let this_1 = profile.op_arrow();
        CheckNoZeroCountNodes(crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetRootNode(
            this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
        ));
        HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    }
}

pub static register_test_SamplingHeapProfiler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfiler() {
    CcTest::ctor(
        register_test_SamplingHeapProfiler.p(),
        Some(TestSamplingHeapProfiler),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfiler.p());
}

pub unsafe fn TestSamplingHeapProfilerRateAgnosticEstimates() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Disable compilation cache to force compilation in both cases
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).compilation_cache, false);
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    // stress_incremental_marking adds randomness to the test.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_incremental_marking, false);
    // warmup compilation
    CompileRun(*simple_sampling_heap_profiler_script.p());
    let mut count_1024: i32 = 0;
    {
        HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 1024, 16, HeapProfiler::kSamplingNoFlags, None);
        CompileRun(*simple_sampling_heap_profiler_script.p());
        let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
        let _profile = rt::guard(&raw mut profile);
        rt::check!(profile.to_bool(), V8_Fatal, c"profile");
        let mut path_to_foo: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"foo".as_ptr()];
        let node_foo = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_2(&raw mut path_to_foo),
        );
        rt::check!(!node_foo.is_null(), V8_Fatal, c"node_foo");
        let mut path_to_bar: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"foo".as_ptr(), c"bar".as_ptr()];
        let node_bar = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_3(&raw mut path_to_bar),
        );
        rt::check!(!node_bar.is_null(), V8_Fatal, c"node_bar");
        // Function bar can be inlined in foo.
        count_1024 = NumberOfAllocations(node_foo).wrapping_add(NumberOfAllocations(node_bar));
        HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    }
    // Sampling at a higher rate should give us similar numbers of objects.
    {
        HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 128, 16, HeapProfiler::kSamplingNoFlags, None);
        CompileRun(*simple_sampling_heap_profiler_script.p());
        let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
        let _profile_2 = rt::guard(&raw mut profile);
        rt::check!(profile.to_bool(), V8_Fatal, c"profile");
        let mut path_to_foo: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"foo".as_ptr()];
        let node_foo = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_2(&raw mut path_to_foo),
        );
        rt::check!(!node_foo.is_null(), V8_Fatal, c"node_foo");
        let mut path_to_bar: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"foo".as_ptr(), c"bar".as_ptr()];
        let node_bar = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_3(&raw mut path_to_bar),
        );
        rt::check!(!node_bar.is_null(), V8_Fatal, c"node_bar");
        // Function bar can be inlined in foo.
        let count_128: i32 = NumberOfAllocations(node_foo).wrapping_add(NumberOfAllocations(node_bar));
        // We should have similar unsampled counts of allocations. Though
        // we will sample different numbers of objects at different rates,
        // the unsampling process should produce similar final estimates
        // at the true number of allocations. However, the process to
        // determine these unsampled counts is probabilisitic so we need to
        // account for error.
        let max_count = count_128.max(count_1024) as f64;
        let min_count = count_128.min(count_1024) as f64;
        let percent_difference: f64 = (max_count - min_count) / min_count;
        let _cmp = CmpLTImpl_f64_f64(percent_difference, 0.1);
        rt::check!(_cmp, V8_Fatal, c"percent_difference < 0.1");
        HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    }
}

pub static register_test_SamplingHeapProfilerRateAgnosticEstimates: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerRateAgnosticEstimates() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerRateAgnosticEstimates.p(),
        Some(TestSamplingHeapProfilerRateAgnosticEstimates),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerRateAgnosticEstimates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerRateAgnosticEstimates.p());
}

pub unsafe fn TestSamplingHeapProfilerApiAllocation() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 256, 16, HeapProfiler::kSamplingNoFlags, None);
    for _ in 0..8i32 * 1024 {
        Object::New(LocalContext::isolate(&raw const env));
    }
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let mut names: [*const i8; 1] = [c"(V8 API)".as_ptr()];
    let node = FindAllocationProfileNode(
        LocalContext::isolate(&raw const env),
        profile.get(),
        ArrayVector_const_i8_ptr_1(&raw mut names),
    );
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerApiAllocation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerApiAllocation() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerApiAllocation.p(),
        Some(TestSamplingHeapProfilerApiAllocation),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerApiAllocation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerApiAllocation.p());
}

pub unsafe fn TestSamplingHeapProfilerApiSamples() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 1024, 16, HeapProfiler::kSamplingNoFlags, None);
    let count = (8i32 * 1024) as usize;
    for _ in 0..count {
        Object::New(LocalContext::isolate(&raw const env));
    }
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let mut nodes_to_visit = __Cr_vector_Node_ptr_71f02::new();
    let _nodes_to_visit = rt::guard(&raw mut nodes_to_visit);
    let mut node_ids = unordered_set_u32::new();
    let _node_ids = rt::guard(&raw mut node_ids);
    let this_1 = profile.op_arrow();
    __Cr_vector_Node_ptr_71f02::push_back(
        &raw mut nodes_to_visit,
        &mut crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetRootNode(
            this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
        ),
    );
    while !__Cr_vector_Node_ptr_71f02::empty(&raw const nodes_to_visit) {
        let node = *__Cr_vector_Node_ptr_71f02::back(&raw mut nodes_to_visit);
        __Cr_vector_Node_ptr_71f02::pop_back(&raw mut nodes_to_visit);
        let _cmp = CmpLTImpl_i32_u32(0, (*node).node_id);
        rt::check!(_cmp, V8_Fatal, c"0 < node->node_id");
        let _cmp = CmpEQImpl_i32_usize(0, unordered_set_u32::count(&raw const node_ids, &raw const (*node).node_id));
        rt::check!(_cmp, V8_Fatal, c"0 == node_ids.count(node->node_id)");
        unordered_set_u32::insert(&raw mut node_ids, &raw const (*node).node_id);
        __Cr_vector_Node_ptr_71f02::insert___wrap_iter_Node_ptr_ptr_0(
            &raw mut nodes_to_visit,
            __Cr___wrap_iter_const_Node_ptr_ptr_e16e5::new_Node_ptr_ptr_0(__Cr_vector_Node_ptr_71f02::end(
                &raw mut nodes_to_visit,
            )),
            __Cr_vector_Node_ptr_71f02::begin(&raw mut (*node).children),
            __Cr_vector_Node_ptr_71f02::end(&raw mut (*node).children),
        );
    }
    let mut total_size: usize = 0;
    let mut samples_set = unordered_set_usize::new();
    let _samples_set = rt::guard(&raw mut samples_set);
    let this_2 = profile.op_arrow();
    let range_1: *const vector_Sample = crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
        this_2 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
    );
    for sample in rt::each(vector_Sample::begin_const(range_1).__i_, vector_Sample::end_const(range_1).__i_) {
        total_size = total_size.wrapping_add((*sample).size.wrapping_mul((*sample).count as usize));
        let _cmp =
            CmpEQImpl_i32_usize(0, unordered_set_usize::count(&raw const samples_set, &raw const (*sample).sample_id));
        rt::check!(_cmp, V8_Fatal, c"0 == samples_set.count(sample.sample_id)");
        let _cmp = CmpEQImpl_i32_usize(1, unordered_set_u32::count(&raw const node_ids, &raw const (*sample).node_id));
        rt::check!(_cmp, V8_Fatal, c"1 == node_ids.count(sample.node_id)");
        let _cmp = CmpGTImpl_u32_i32((*sample).node_id, 0);
        rt::check!(_cmp, V8_Fatal, c"sample.node_id > 0");
        let _cmp = CmpGTImpl_usize_i32((*sample).sample_id, 0);
        rt::check!(_cmp, V8_Fatal, c"sample.sample_id > 0");
        unordered_set_usize::__Cr_insert_usize_ref_a9a43(&raw mut samples_set, &raw const (*sample).sample_id);
    }
    let object_size: usize = rt::div(total_size, count);
    let _cmp = CmpGEImpl_usize_usize(object_size, size_of::<*mut rt::c_void>() * 2);
    rt::check!(_cmp, V8_Fatal, c"object_size >= sizeof(void*) * 2");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerApiSamples: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerApiSamples() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerApiSamples.p(),
        Some(TestSamplingHeapProfilerApiSamples),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerApiSamples".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerApiSamples.p());
}

pub unsafe fn TestSamplingHeapProfilerSetInterval() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    let initial_interval: usize = 1024;
    let updated_interval: usize = 4096;
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, initial_interval, 16, HeapProfiler::kSamplingNoFlags, None);
    CompileRun(c"for (var i = 0; i < 1024; i++) new Array(64);".as_ptr());
    let mut samples_before = rt::room!(vector_Sample);
    HeapProfiler::GetSamplingHeapProfilerSamples(&raw mut samples_before, heap_profiler);
    let _samples_before = rt::guard(&raw mut samples_before);
    let _cmp = CmpGTImpl_usize_u32(vector_Sample::size(&raw const samples_before), 0);
    rt::check!(_cmp, V8_Fatal, c"samples_before.size() > 0u");
    let mut max_id_before: usize = 0;
    for s in
        rt::each(vector_Sample::begin(&raw mut samples_before).__i_, vector_Sample::end(&raw mut samples_before).__i_)
    {
        let _cmp = CmpEQImpl_usize_usize(initial_interval, (*s).sample_interval);
        rt::check!(_cmp, V8_Fatal, c"initial_interval == s.sample_interval");
        if (*s).sample_id > max_id_before {
            max_id_before = (*s).sample_id;
        }
    }
    HeapProfiler::SetSamplingHeapProfilerInterval(heap_profiler, updated_interval);
    CompileRun(c"for (var i = 0; i < 1024; i++) new Array(64);".as_ptr());
    let mut saw_new_sample: bool = false;
    {
        let mut range_2 = rt::room!(vector_Sample);
        HeapProfiler::GetSamplingHeapProfilerSamples(&raw mut range_2, heap_profiler);
        let ___range1 = rt::guard(&raw mut range_2);
        for s in rt::each(vector_Sample::begin(&raw mut range_2).__i_, vector_Sample::end(&raw mut range_2).__i_) {
            if (*s).sample_id > max_id_before {
                let _cmp = CmpEQImpl_usize_usize(updated_interval, (*s).sample_interval);
                rt::check!(_cmp, V8_Fatal, c"updated_interval == s.sample_interval");
                saw_new_sample = true;
            } else {
                let _cmp = CmpEQImpl_usize_usize(initial_interval, (*s).sample_interval);
                rt::check!(_cmp, V8_Fatal, c"initial_interval == s.sample_interval");
            }
        }
    }
    rt::check!(saw_new_sample, V8_Fatal, c"saw_new_sample");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSetInterval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSetInterval() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSetInterval.p(),
        Some(TestSamplingHeapProfilerSetInterval),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSetInterval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSetInterval.p());
}

pub unsafe fn TestSamplingHeapProfilerSampleIntervalSurvivesGC() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    let interval: usize = 1024;
    HeapProfiler::StartSamplingHeapProfiler(
        heap_profiler,
        interval,
        16,
        HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC,
        None,
    );
    CompileRun(c"for (var i = 0; i < 1024; i++) new Array(64);".as_ptr());
    InvokeMajorGC(CcTest::heap());
    let mut saw_dead: bool = false;
    {
        let mut range_1 = rt::room!(vector_Sample);
        HeapProfiler::GetSamplingHeapProfilerSamples(&raw mut range_1, heap_profiler);
        let ___range1 = rt::guard(&raw mut range_1);
        for s in rt::each(vector_Sample::begin(&raw mut range_1).__i_, vector_Sample::end(&raw mut range_1).__i_) {
            let _cmp = CmpEQImpl_usize_usize(interval, (*s).sample_interval);
            rt::check!(_cmp, V8_Fatal, c"interval == s.sample_interval");
            if !(*s).is_live {
                saw_dead = true;
            }
        }
    }
    rt::check!(saw_dead, V8_Fatal, c"saw_dead");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSampleIntervalSurvivesGC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSampleIntervalSurvivesGC() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSampleIntervalSurvivesGC.p(),
        Some(TestSamplingHeapProfilerSampleIntervalSurvivesGC),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleIntervalSurvivesGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSampleIntervalSurvivesGC.p());
}

pub unsafe fn TestSamplingHeapProfilerSetIntervalNoop() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Safe before Start.
    HeapProfiler::SetSamplingHeapProfilerInterval(heap_profiler, 2048);
    let _cmp: bool = {
        rt::temp!(t_1, vector_Sample);
        HeapProfiler::GetSamplingHeapProfilerSamples(t_1.p(), heap_profiler);
        CmpEQImpl_u32_usize(0, vector_Sample::size(t_1.live()))
    };
    rt::check!(_cmp, V8_Fatal, c"0u == heap_profiler->GetSamplingHeapProfilerSamples().size()");
    // Safe after Stop.
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 1024, 16, HeapProfiler::kSamplingNoFlags, None);
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    HeapProfiler::SetSamplingHeapProfilerInterval(heap_profiler, 2048);
    let _cmp: bool = {
        rt::temp!(t_2, vector_Sample);
        HeapProfiler::GetSamplingHeapProfilerSamples(t_2.p(), heap_profiler);
        CmpEQImpl_u32_usize(0, vector_Sample::size(t_2.live()))
    };
    rt::check!(_cmp, V8_Fatal, c"0u == heap_profiler->GetSamplingHeapProfilerSamples().size()");
}

pub static register_test_SamplingHeapProfilerSetIntervalNoop: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSetIntervalNoop() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSetIntervalNoop.p(),
        Some(TestSamplingHeapProfilerSetIntervalNoop),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSetIntervalNoop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSetIntervalNoop.p());
}

pub unsafe fn TestSamplingHeapProfilerLeftTrimming() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, HeapProfiler::kSamplingNoFlags, None);
    CompileRun(c"for (var j = 0; j < 500; ++j) {\n  var a = [];\n  for (var i = 0; i < 5; ++i)\n      a[i] = i;\n  for (var i = 0; i < 3; ++i)\n      a.shift();\n}\n".as_ptr());
    InvokeMinorGC(CcTest::heap());
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerLeftTrimming: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerLeftTrimming() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerLeftTrimming.p(),
        Some(TestSamplingHeapProfilerLeftTrimming),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerLeftTrimming".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerLeftTrimming.p());
}

pub unsafe fn TestSamplingHeapProfilerLargeInterval() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::StartSamplingHeapProfiler(
        heap_profiler,
        (512i32 * 1024) as usize,
        16,
        HeapProfiler::kSamplingNoFlags,
        None,
    );
    for _ in 0..8i32 * 1024 {
        FactoryBase_Factory::NewFixedArray(
            crate::src::execution::isolate::Isolate::factory(CcTest::i_isolate()) as *mut FactoryBase_Factory,
            1024,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
    }
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let mut names: [*const i8; 1] = [c"(IDLE)".as_ptr()];
    let node = FindAllocationProfileNode(
        LocalContext::isolate(&raw const env),
        profile.get(),
        ArrayVector_const_i8_ptr_1(&raw mut names),
    );
    rt::check!(!node.is_null(), V8_Fatal, c"node");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerLargeInterval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerLargeInterval() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerLargeInterval.p(),
        Some(TestSamplingHeapProfilerLargeInterval),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerLargeInterval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerLargeInterval.p());
}

pub unsafe fn TestSamplingHeapProfilerSampleWithoutGCFlags() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 1024, 16, HeapProfiler::kSamplingNoFlags, None);
    // Allocate objects that will be retained
    CompileRun(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\n".as_ptr());
    CompileRun(c"for (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let this_1 = profile.op_arrow();
    let samples: *const vector_Sample = crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
        this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
    );
    rt::check!(!vector_Sample::empty(samples), V8_Fatal, c"!samples.empty()");
    for sample in rt::each(vector_Sample::begin_const(samples).__i_, vector_Sample::end_const(samples).__i_) {
        rt::check!((*sample).is_live, V8_Fatal, c"sample.is_live");
    }
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSampleWithoutGCFlags: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSampleWithoutGCFlags() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSampleWithoutGCFlags.p(),
        Some(TestSamplingHeapProfilerSampleWithoutGCFlags),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleWithoutGCFlags".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSampleWithoutGCFlags.p());
}

pub unsafe fn TestSamplingHeapProfilerSampleIsLive() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::StartSamplingHeapProfiler(
        heap_profiler,
        64,
        16,
        (HeapProfiler::kSamplingForceGC as i32 | HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC as i32)
            as HeapProfiler_SamplingFlags,
        None,
    );
    // Allocate objects that will be retained
    CompileRun(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\n".as_ptr());
    CompileRun(c"for (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let this_1 = profile.op_arrow();
    let samples: *const vector_Sample = crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
        this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
    );
    rt::check!(!vector_Sample::empty(samples), V8_Fatal, c"!samples.empty()");
    let mut live_samples: i32 = 0;
    let mut dead_samples: i32 = 0;
    for sample in rt::each(vector_Sample::begin_const(samples).__i_, vector_Sample::end_const(samples).__i_) {
        if (*sample).is_live {
            live_samples = live_samples.wrapping_add(1);
        } else {
            dead_samples = dead_samples.wrapping_add(1);
        }
    }
    let _cmp = CmpGTImpl_i32_i32(live_samples, 0);
    rt::check!(_cmp, V8_Fatal, c"live_samples > 0");
    let _cmp = CmpGTImpl_i32_i32(dead_samples, 0);
    rt::check!(_cmp, V8_Fatal, c"dead_samples > 0");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSampleIsLive: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSampleIsLive() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSampleIsLive.p(),
        Some(TestSamplingHeapProfilerSampleIsLive),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleIsLive".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSampleIsLive.p());
}

pub static sample_context_calls: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn CountingSampleContextExtractor(p1: *mut Isolate) -> *mut rt::c_void {
    *sample_context_calls.p() = (*sample_context_calls.p()).wrapping_add(1);
    (*sample_context_calls.p() << 1) as *mut rt::c_void
}

pub unsafe fn NullSampleContextExtractor(p1: *mut Isolate) -> *mut rt::c_void {
    *sample_context_calls.p() = (*sample_context_calls.p()).wrapping_add(1);
    std::ptr::null_mut::<rt::c_void>()
}

// Checks that each sample's context is the one the counting extractor returned
// for it, and returns the number of samples whose object was collected.
pub unsafe fn CheckCountingSampleContexts(samples: *const vector_Sample) -> usize {
    rt::check!(!vector_Sample::empty(samples), V8_Fatal, c"!samples.empty()");
    let mut dead_samples: usize = 0;
    for sample in rt::each(vector_Sample::begin_const(samples).__i_, vector_Sample::end_const(samples).__i_) {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(((*sample).sample_id << 1) as *mut rt::c_void, (*sample).context);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(sample.sample_id << 1) == sample.context");
        if !(*sample).is_live {
            dead_samples = dead_samples.wrapping_add(1);
        }
    }
    dead_samples
}

pub unsafe fn TestSamplingHeapProfilerSampleContext() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    *sample_context_calls.p() = 0;
    rt::check!(HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, (HeapProfiler::kSamplingForceGC as i32 | HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC as i32 | HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC as i32) as HeapProfiler_SamplingFlags, Some(CountingSampleContextExtractor)), V8_Fatal, c"heap_profiler->StartSamplingHeapProfiler( 64, 16, static_cast<v8::HeapProfiler::SamplingFlags>( v8::HeapProfiler::kSamplingForceGC | v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC | v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC), CountingSampleContextExtractor)");
    CompileRun(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\nfor (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let this_1 = profile.op_arrow();
    let _cmp = CmpGTImpl_usize_i32(
        CheckCountingSampleContexts(crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
            this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
        )),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"CheckCountingSampleContexts(profile->GetSamples()) > 0");
    {
        rt::temp!(t_2, vector_Sample);
        HeapProfiler::GetSamplingHeapProfilerSamples(t_2.p(), heap_profiler);
        CheckCountingSampleContexts(t_2.live())
    };
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSampleContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSampleContext() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSampleContext.p(),
        Some(TestSamplingHeapProfilerSampleContext),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSampleContext.p());
}

pub unsafe fn TestSamplingHeapProfilerSampleContextMinorGC() {
    // The samples must be collected by a minor GC.
    if FlagValues::single_generation.to_bool()
        || (*v8_flags.p()).gc_global.to_bool()
        || (*v8_flags.p()).stress_compaction.to_bool()
    {
        return;
    }
    let mut manual_gc_scope = rt::room!(ManualGCScope);
    ManualGCScope::ctor(&raw mut manual_gc_scope, *CcTest_isolate_.p() as *mut crate::src::execution::isolate::Isolate);
    let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    *sample_context_calls.p() = 0;
    rt::check!(HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC, Some(CountingSampleContextExtractor)), V8_Fatal, c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC, CountingSampleContextExtractor)");
    CompileRun(c"for (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    {
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, CcTest::heap());
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        InvokeMinorGC(CcTest::heap());
    }
    rt::check!(
        Heap::IsYoungGenerationCollector(Heap::current_or_last_garbage_collector(CcTest::heap())),
        V8_Fatal,
        c"i::Heap::IsYoungGenerationCollector( CcTest::heap()->current_or_last_garbage_collector())"
    );
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let this_1 = profile.op_arrow();
    let _cmp = CmpGTImpl_usize_i32(
        CheckCountingSampleContexts(crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
            this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
        )),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"CheckCountingSampleContexts(profile->GetSamples()) > 0");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSampleContextMinorGC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSampleContextMinorGC() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSampleContextMinorGC.p(),
        Some(TestSamplingHeapProfilerSampleContextMinorGC),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleContextMinorGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSampleContextMinorGC.p());
}

pub unsafe fn TestSamplingHeapProfilerNullSampleContext() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    {
        let mut t_1 = rt::room!([Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>; 2]);
        *(&raw mut t_1 as *mut Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>) = None;
        *(&raw mut t_1 as *mut Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>).add(1) =
            Some(NullSampleContextExtractor);
        let range_1 = initializer_list_fn {
            __begin_: &raw mut t_1 as *const Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
            __size_: 2,
        };
        for extractor in rt::values(range_1.begin(), range_1.end()) {
            *sample_context_calls.p() = 0;
            rt::check!(
                HeapProfiler::StartSamplingHeapProfiler(
                    heap_profiler,
                    64,
                    16,
                    HeapProfiler::kSamplingNoFlags,
                    extractor
                ),
                V8_Fatal,
                c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingNoFlags, extractor)"
            );
            CompileRun(c"var retained = [];\nfor (var i = 0; i < 100; i++) retained.push(new Array(10));\n".as_ptr());
            let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
            let _profile = rt::guard(&raw mut profile);
            rt::check!(profile.to_bool(), V8_Fatal, c"profile");
            let this_2 = profile.op_arrow();
            rt::check!(
                !vector_Sample::empty(crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
                    this_2 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile
                )),
                V8_Fatal,
                c"!profile->GetSamples().empty()"
            );
            let this_3 = profile.op_arrow();
            let range_2: *const vector_Sample =
                crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
                    this_3 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile,
                );
            for sample in rt::each(vector_Sample::begin_const(range_2).__i_, vector_Sample::end_const(range_2).__i_) {
                rt::check!((*sample).context.is_null(), V8_Fatal, c"(sample.context) == nullptr");
            }
            let _cmp = CmpEQImpl_bool_bool(extractor.is_none(), *sample_context_calls.p() == 0);
            rt::check!(_cmp, V8_Fatal, c"extractor == nullptr == sample_context_calls == 0");
            HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
        }
    }
}

pub static register_test_SamplingHeapProfilerNullSampleContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerNullSampleContext() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerNullSampleContext.p(),
        Some(TestSamplingHeapProfilerNullSampleContext),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerNullSampleContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerNullSampleContext.p());
}

pub static lookup_map: rt::Global<*mut Global_Map> = rt::Global::new(std::ptr::null_mut::<Global_Map>());

pub static lookup_key: rt::Global<*mut Global_Object> = rt::Global::new(std::ptr::null_mut::<Global_Object>());

pub static lookup_hits: rt::Global<i32> = rt::Global::new(0);

pub static lookup_failures: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn MapLookupSampleContextExtractor(isolate: *mut Isolate) -> *mut rt::c_void {
    let mut found: bool = false;
    crate::include::v8_container::Map::Get_Local_Value(
        Local_Map::op_arrow(&PersistentBase_Map::Get(*lookup_map.p() as *const PersistentBase_Map, isolate)),
        Local_Value::new_Object(PersistentBase_Object::Get(*lookup_key.p() as *const PersistentBase_Object, isolate)),
        &raw mut found,
    );
    if found {
        *lookup_hits.p() = (*lookup_hits.p()).wrapping_add(1);
    } else {
        *lookup_failures.p() = (*lookup_failures.p()).wrapping_add(1);
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn TestSamplingHeapProfilerMapLookupInExtractor() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let mut map =
        Global_Map::new_Map(isolate, CompileRun(c"var key = {}; var map = new Map([[key, 1]]); map".as_ptr()).As_Map());
    let _map = rt::guard(&raw mut map);
    let mut key = Global_Object::new_Object(isolate, CompileRun(c"key".as_ptr()).As_Object());
    let _key = rt::guard(&raw mut key);
    *lookup_map.p() = &raw mut map;
    *lookup_key.p() = &raw mut key;
    *lookup_failures.p() = 0;
    *lookup_hits.p() = 0;
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    rt::check!(HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, HeapProfiler::kSamplingNoFlags, Some(MapLookupSampleContextExtractor)), V8_Fatal, c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingNoFlags, MapLookupSampleContextExtractor)");
    // Growing and shrinking the Map allocates replacement tables, so some
    // lookups run before the replacement is installed. They must still find
    // the key.
    CompileRun(c"for (var i = 0; i < 100; i++) {\n  var others = [];\n  for (var j = 0; j < 40; j++) others.push({});\n  for (var j = 0; j < 40; j++) map.set(others[j], j);\n  for (var j = 0; j < 40; j++) map.delete(others[j]);\n}\n".as_ptr());
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    *lookup_map.p() = std::ptr::null_mut::<Global_Map>();
    *lookup_key.p() = std::ptr::null_mut::<Global_Object>();
    let _cmp = CmpGTImpl_i32_i32(*lookup_hits.p(), 0);
    rt::check!(_cmp, V8_Fatal, c"lookup_hits > 0");
    let _cmp = CmpEQImpl_i32_i32(0, *lookup_failures.p());
    rt::check!(_cmp, V8_Fatal, c"0 == lookup_failures");
}

pub static register_test_SamplingHeapProfilerMapLookupInExtractor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerMapLookupInExtractor() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerMapLookupInExtractor.p(),
        Some(TestSamplingHeapProfilerMapLookupInExtractor),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerMapLookupInExtractor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerMapLookupInExtractor.p());
}

pub unsafe fn TestHeapSnapshotPrototypeNotJSReceiver() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    CompileRun(c"function object() {}object.prototype = 42;".as_ptr());
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
}

pub static register_test_HeapSnapshotPrototypeNotJSReceiver: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotPrototypeNotJSReceiver() {
    CcTest::ctor(
        register_test_HeapSnapshotPrototypeNotJSReceiver.p(),
        Some(TestHeapSnapshotPrototypeNotJSReceiver),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotPrototypeNotJSReceiver".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotPrototypeNotJSReceiver.p());
}

pub unsafe fn TestSamplingHeapProfilerSampleDuringDeopt() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    // Small sample interval to force each object to be sampled.
    HeapProfiler::StartSamplingHeapProfiler(
        heap_profiler,
        kTaggedSize as usize,
        16,
        HeapProfiler::kSamplingNoFlags,
        None,
    );
    // Lazy deopt from runtime call from inlined callback function.
    let source: *const i8 = c"var b =   [1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25];(function f() {  var result = 0;  var lazyDeopt = function(deopt) {    var callback = function(v,i,o) {      result += i;      if (i == 13 && deopt) {          %DeoptimizeNow();      }      return v;    };    b.map(callback);  };  %PrepareFunctionForOptimization(lazyDeopt);  lazyDeopt();  lazyDeopt();  %OptimizeFunctionOnNextCall(lazyDeopt);  lazyDeopt();  lazyDeopt(true);  lazyDeopt();})();".as_ptr();
    CompileRun(source);
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerSampleDuringDeopt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerSampleDuringDeopt() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerSampleDuringDeopt.p(),
        Some(TestSamplingHeapProfilerSampleDuringDeopt),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleDuringDeopt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerSampleDuringDeopt.p());
}

pub unsafe fn TestSamplingHeapProfilerFunctionNameChange() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    if (*v8_flags.p()).flush_bytecode.to_bool() || (*v8_flags.p()).flush_baseline_code.to_bool() {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_flush_code, true);
        FlagList::EnforceFlagImplications();
    }
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).sampling_heap_profiler_suppress_randomness, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    if (*v8_flags.p()).stress_sampling_allocation_profiler.to_i32() > 0 {
        HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
    }
    rt::check!(
        HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 64, 16, HeapProfiler::kSamplingNoFlags, None),
        V8_Fatal,
        c"heap_profiler->StartSamplingHeapProfiler(64)"
    );
    CompileRun(c"var retained = [];\nfunction Outer() {\n  return (function() {\n    var a = {};\n    a.b = function() {\n      for (var i = 0; i < 128; ++i) retained.push(new Array(64));\n    };\n    a.b();\n  });\n}\nvar inner = Outer();\ninner();\n%CollectGarbage(0);\ninner();\nfunction runEvalClass() {\n  var C = eval('class C extends Array {}; for (var i = 0; i < 128; ++i) retained.push(new Array(64)); C');\n  for (var i = 0; i < 128; ++i) retained.push(new C(64));\n}\nrunEvalClass();\n".as_ptr());
    let mut profile = unique_ptr_AllocationProfile::new_7ca7(HeapProfiler::GetAllocationProfile(heap_profiler));
    let _profile = rt::guard(&raw mut profile);
    rt::check!(profile.to_bool(), V8_Fatal, c"profile");
    let this_1 = profile.op_arrow();
    rt::check!(
        !vector_Sample::empty(crate::src::profiler::sampling_heap_profiler::AllocationProfile::GetSamples(
            this_1 as *mut crate::src::profiler::sampling_heap_profiler::AllocationProfile
        )),
        V8_Fatal,
        c"!profile->GetSamples().empty()"
    );
    if (*v8_flags.p()).lazy.to_bool() {
        let expected_ab_name: *const i8 =
            if (*v8_flags.p()).max_lazy.to_bool() { c"a.b".as_ptr() } else { c"Outer.a.b".as_ptr() };
        let mut path_to_ab: [*const i8; 3] = [rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr(), expected_ab_name];
        let node_ab = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_3(&raw mut path_to_ab),
        );
        rt::check!(!node_ab.is_null(), V8_Fatal, c"(node_ab) != nullptr");
        let _cmp = CmpGTImpl_i32_i32(NumberOfAllocations(node_ab), 0);
        rt::check!(_cmp, V8_Fatal, c"NumberOfAllocations(node_ab) > 0");
    } else {
        let mut path_to_script: [*const i8; 1] = [rt::EMPTY.as_ptr()];
        let node_script = FindAllocationProfileNode(
            LocalContext::isolate(&raw const env),
            profile.get(),
            ArrayVector_const_i8_ptr_1(&raw mut path_to_script),
        );
        rt::check!(!node_script.is_null(), V8_Fatal, c"(node_script) != nullptr");
        let _cmp = CmpGEImpl_usize_u32(__Cr_vector_Node_ptr_71f02::size(&raw const (*node_script).children), 2);
        rt::check!(_cmp, V8_Fatal, c"node_script->children.size() >= 2u");
    }
    let mut path_to_eval: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"runEvalClass".as_ptr(), rt::EMPTY.as_ptr()];
    let node_eval = FindAllocationProfileNode(
        LocalContext::isolate(&raw const env),
        profile.get(),
        ArrayVector_const_i8_ptr_3(&raw mut path_to_eval),
    );
    rt::check!(!node_eval.is_null(), V8_Fatal, c"(node_eval) != nullptr");
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_SamplingHeapProfilerFunctionNameChange: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SamplingHeapProfilerFunctionNameChange() {
    CcTest::ctor(
        register_test_SamplingHeapProfilerFunctionNameChange.p(),
        Some(TestSamplingHeapProfilerFunctionNameChange),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerFunctionNameChange".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SamplingHeapProfilerFunctionNameChange.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestQueryObjectPredicate {
    pub base: QueryObjectPredicate,
    pub context_: Local_Context,
    pub symbol_: Local_Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestQueryObjectPredicate_vtable {
    pub destroy: unsafe fn(*mut TestQueryObjectPredicate),
    pub delete: unsafe fn(*mut TestQueryObjectPredicate),
    pub Filter: unsafe fn(*mut TestQueryObjectPredicate, usize) -> bool,
}

pub static TestQueryObjectPredicate_VTABLE: rt::Const<(rt::VTable<TestQueryObjectPredicate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestQueryObjectPredicate_vtable {
            destroy: TestQueryObjectPredicate::dtor,
            delete: |p0| unsafe {
                TestQueryObjectPredicate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Filter: |p0, p1| unsafe { TestQueryObjectPredicate::Filter(p0, rt::same_bytes(p1)) },
        },
    },));

impl TestQueryObjectPredicate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { QueryObjectPredicate::dtor(this as *mut QueryObjectPredicate); }

    #[inline]
    pub unsafe fn new(context: Local_Context, symbol: Local_Symbol) -> Self {
        let mut this = Self { base: QueryObjectPredicate::new(), context_: context, symbol_: symbol };
        this.base.vptr = &raw const TestQueryObjectPredicate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Filter(this: *mut Self, object: Local_Object) -> bool {
        Object::HasOwnProperty_Local_Name(
            Local_Object::op_arrow(&raw const object),
            (*this).context_,
            Local_Name::new_Symbol((*this).symbol_),
        )
        .FromMaybe(&false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeAllQueryObjectPredicate {
    pub base: QueryObjectPredicate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeAllQueryObjectPredicate_vtable {
    pub destroy: unsafe fn(*mut IncludeAllQueryObjectPredicate),
    pub delete: unsafe fn(*mut IncludeAllQueryObjectPredicate),
    pub Filter: unsafe fn(*mut IncludeAllQueryObjectPredicate, usize) -> bool,
}

pub static IncludeAllQueryObjectPredicate_VTABLE: rt::Const<(rt::VTable<IncludeAllQueryObjectPredicate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncludeAllQueryObjectPredicate_vtable {
            destroy: IncludeAllQueryObjectPredicate::dtor,
            delete: |p0| unsafe {
                IncludeAllQueryObjectPredicate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Filter: |p0, p1| unsafe { IncludeAllQueryObjectPredicate::Filter(p0, rt::same_bytes(p1)) },
        },
    },));

impl IncludeAllQueryObjectPredicate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { QueryObjectPredicate::dtor(this as *mut QueryObjectPredicate); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: QueryObjectPredicate::new() };
        this.base.vptr = &raw const IncludeAllQueryObjectPredicate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Filter(this: *mut Self, object: Local_Object) -> bool { true }
}

pub unsafe fn TestQueryObjects() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(&raw const env);
    let sym = Symbol::New(isolate, v8_str(c"query_object_test".as_ptr()));
    Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
        context,
        Local_Value::new_String_(v8_str(c"test_symbol".as_ptr())),
        Local_Value::new_Symbol(sym),
    )
    .Check();
    let arr = CompileRun(c"\n      const arr = [];\n      for (let i = 0; i < 10; ++i) {\n        arr.push({[test_symbol]: true});\n      }\n      arr;\n    ".as_ptr());
    Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
        context,
        Local_Value::new_String_(v8_str(c"arr".as_ptr())),
        arr,
    )
    .Check();
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    {
        let mut predicate = TestQueryObjectPredicate::new(context, sym);
        let mut out = vector_Global_Object::new();
        let _out = rt::guard(&raw mut out);
        HeapProfiler::QueryObjects(
            heap_profiler,
            context,
            &raw mut predicate as *mut QueryObjectPredicate,
            &raw mut out,
        );
        let _cmp = CmpEQImpl_usize_i32(vector_Global_Object::size(&raw const out), 10);
        rt::check!(_cmp, V8_Fatal, c"out.size() == 10");
        let mut i: usize = 0;
        while i < vector_Global_Object::size(&raw const out) {
            rt::check!(
                Object::HasOwnProperty_Local_Name(
                    Local_Object::op_arrow(&PersistentBase_Object::Get(
                        vector_Global_Object::op_index(&raw mut out, i) as *const PersistentBase_Object,
                        isolate
                    )),
                    context,
                    Local_Name::new_Symbol(sym)
                )
                .FromMaybe(&false),
                V8_Fatal,
                c"out[i].Get(isolate)->HasOwnProperty(context, sym).FromMaybe(false)"
            );
            i = i.wrapping_add(1);
        }
    }
    {
        let mut predicate = IncludeAllQueryObjectPredicate::new();
        let mut out = vector_Global_Object::new();
        let _out_2 = rt::guard(&raw mut out);
        HeapProfiler::QueryObjects(
            heap_profiler,
            context,
            &raw mut predicate as *mut QueryObjectPredicate,
            &raw mut out,
        );
        let _cmp = CmpGEImpl_usize_i32(vector_Global_Object::size(&raw const out), 10);
        rt::check!(_cmp, V8_Fatal, c"out.size() >= 10");
    }
}

pub static register_test_QueryObjects: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_QueryObjects() {
    CcTest::ctor(
        register_test_QueryObjects.p(),
        Some(TestQueryObjects),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"QueryObjects".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_QueryObjects.p());
}

pub unsafe fn TestWeakReference() {
    let isolate = CcTest::isolate();
    let i_isolate = CcTest::i_isolate();
    let factory = crate::src::execution::isolate::Isolate::factory(i_isolate);
    let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(i_isolate));
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    // Create a FeedbackVector.
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        Isolate::GetCurrentContext(isolate),
        String_::NewFromUtf8Literal_18(
            isolate,
            c"function foo() {}".as_ptr() as *const [i8; 18],
            new_string_type::kNormal,
        ),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let value = Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), Isolate::GetCurrentContext(isolate));
    rt::check!(!value.IsEmpty(), V8_Fatal, c"!value.IsEmpty()");
    let obj = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(
        Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(v8_Local_Script_c65f6::op_deref(&raw const script), false),
    );
    let shared_function = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(Cast_JSFunction_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()),
        i_isolate,
    );
    let feedback_cell_array = ClosureFeedbackCellArray::New(i_isolate, shared_function, allocation_type::kYoung);
    let fv = DirectHandle_FeedbackVector::new_FeedbackVector(Factory::NewFeedbackVector(
        factory,
        shared_function,
        feedback_cell_array,
        direct_handle_FeedbackCell_Tagged_FeedbackCell(
            JSFunction::raw_feedback_cell(
                Cast_JSFunction_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            i_isolate,
        ),
    ));
    // Create a Code object.
    rt::large!(assm, Assembler);
    Assembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_ref(
        assm,
        &variant_Zone_ptr_AccountingAllocator_ptr::new_2c4c(crate::src::execution::isolate::Isolate::allocator(
            i_isolate,
        )),
        &AssemblerOptions {
            record_reloc_info_for_serialization: true,
            enable_root_relative_access: false,
            enable_simulator_code: false,
            isolate_independent_code: false,
            builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
            use_pc_relative_calls_and_jumps_for_mksnapshot: false,
            generating_embedded_builtin: false,
            code_range_base: 0,
            collect_win64_unwind_info: false,
            emit_code_comments: FlagValues::code_comments.to_bool(),
            is_wasm: false,
        },
        unique_ptr_AssemblerBuffer::new_default_delete_AssemblerBuffer_0(),
    );
    let _assm = rt::guard(assm);
    Assembler::nop(assm);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(assm, i_isolate, &raw mut desc);
    let code: DirectHandle_Code = {
        let mut t_1 = rt::room!(Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(&raw mut t_1, i_isolate, &raw const desc, code_kind::FOR_TESTING);
        DirectHandle_Code::new_Code(Factory_CodeBuilder::Build(&raw mut t_1))
    };
    rt::check!(IsCode_Tagged_HeapObject(code.op_deref().base), V8_Fatal, c"IsCode(*code)");
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
}

pub static register_test_WeakReference: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_WeakReference() {
    CcTest::ctor(
        register_test_WeakReference.p(),
        Some(TestWeakReference),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"WeakReference".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_WeakReference.p());
}

pub unsafe fn TestBug8373_1() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::StartSamplingHeapProfiler(heap_profiler, 100, 16, HeapProfiler::kSamplingNoFlags, None);
    HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    // Causes the StringsStorage to be deleted.
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
    // Triggers an allocation sample that tries to use the StringsStorage.
    for _ in 0..2i32 * 1024 {
        CompileRun(c"new Array(64);new Uint8Array(16);".as_ptr());
    }
    HeapProfiler::StopSamplingHeapProfiler(heap_profiler);
}

pub static register_test_Bug8373_1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Bug8373_1() {
    CcTest::ctor(
        register_test_Bug8373_1.p(),
        Some(TestBug8373_1),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"Bug8373_1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_Bug8373_1.p());
}

pub unsafe fn TestBug8373_2() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    // Causes the StringsStorage to be deleted.
    HeapProfiler::DeleteAllHeapSnapshots(heap_profiler);
    // Triggers an allocations that try to use the StringsStorage.
    for _ in 0..2i32 * 1024 {
        CompileRun(c"new Array(64);new Uint8Array(16);".as_ptr());
    }
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_Bug8373_2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Bug8373_2() {
    CcTest::ctor(
        register_test_Bug8373_2.p(),
        Some(TestBug8373_2),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"Bug8373_2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_Bug8373_2.p());
}

pub unsafe fn TestHeapSnapshotDeleteDuringTakeSnapshot() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(&raw const env)));
    let heap_profiler = Isolate::GetHeapProfiler(LocalContext::isolate(&raw const env));
    let mut gc_calls: i32 = 0;
    let mut handle = Global_Object::new();
    let _handle = rt::guard(&raw mut handle);
    let isolate = LocalContext::isolate(&raw const env);
    let heap = crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
    {
        let data: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData = rt::new_at(
            rt::operator_new(size_of::<TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData>())
                as *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData,
            TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData {
                snapshot: HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new()),
                gc_calls: &raw mut gc_calls,
                handle: &raw mut handle,
            },
        );
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        PersistentBase_Object::Reset_Object(&raw mut handle.base, isolate, &Object::New(isolate));
        PersistentBase_Object::SetWeak_WeakData(
            &raw mut handle.base,
            data,
            TestHeapSnapshotDeleteDuringTakeSnapshot_Lambda::to_fn(&TestHeapSnapshotDeleteDuringTakeSnapshot_Lambda {
                _empty: 0,
            }),
            weak_callback_type::kParameter,
        );
    }
    let _cmp = CmpEQImpl_i32_i32(gc_calls, 0);
    rt::check!(_cmp, V8_Fatal, c"gc_calls == 0");
    // We need to invoke GC without stack, otherwise some objects may survive.
    let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, heap);
    let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
    // For the same reason, we need to take the snapshot without scanning the
    // stack.
    let mut options = HeapProfiler_HeapSnapshotOptions::new();
    options.stack_state = embedder_stack_state::kNoHeapPointers;
    rt::check!(
        ValidateSnapshot(HeapProfiler::TakeHeapSnapshot(heap_profiler, &raw const options), 3),
        V8_Fatal,
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot(options))"
    );
    let _cmp = CmpEQImpl_i32_i32(gc_calls, 1);
    rt::check!(_cmp, V8_Fatal, c"gc_calls == 1");
}

pub static register_test_HeapSnapshotDeleteDuringTakeSnapshot: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotDeleteDuringTakeSnapshot() {
    CcTest::ctor(
        register_test_HeapSnapshotDeleteDuringTakeSnapshot.p(),
        Some(TestHeapSnapshotDeleteDuringTakeSnapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotDeleteDuringTakeSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotDeleteDuringTakeSnapshot.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData {
    pub snapshot: *const HeapSnapshot,
    pub gc_calls: *mut i32,
    pub handle: *mut Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotDeleteDuringTakeSnapshot_Lambda {
    pub _empty: u8,
}

impl TestHeapSnapshotDeleteDuringTakeSnapshot_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *const WeakCallbackInfo_WeakData) { Self::call(std::ptr::null::<Self>(), data); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const WeakCallbackInfo_WeakData)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *const WeakCallbackInfo_WeakData) {
        let mut weakdata =
            unique_ptr_WeakData::new_default_delete_WeakData_0(WeakCallbackInfo_WeakData::GetParameter(data));
        let _weakdata = rt::guard(&raw mut weakdata);
        HeapSnapshot::Delete((*weakdata.op_arrow()).snapshot as *mut HeapSnapshot);
        let p_1 = (*weakdata.op_arrow()).gc_calls;
        *p_1 = (*p_1).wrapping_add(1);
        PersistentBase_Object::Reset((*weakdata.op_arrow()).handle as *mut PersistentBase_Object);
    }
}

pub unsafe fn TestObjectRetainedInHandle() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    // Allocate an array and keep a handle to it.
    let handle = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
        1024,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    rt::check!(!handle.is_null(), V8_Fatal, c"!handle.is_null()");
}

pub static register_test_ObjectRetainedInHandle: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ObjectRetainedInHandle() {
    CcTest::ctor(
        register_test_ObjectRetainedInHandle.p(),
        Some(TestObjectRetainedInHandle),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ObjectRetainedInHandle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ObjectRetainedInHandle.p());
}

pub unsafe fn TestObjectRetainedInDirectHandle() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    // Allocate an array and keep a direct handle to it.
    let mut direct = DirectHandle_FixedArray::new();
    {
        // Make sure the temporary indirect handle goes away.
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        direct = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
            1024,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
    }
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    rt::check!(!direct.is_null(), V8_Fatal, c"!direct.is_null()");
}

pub static register_test_ObjectRetainedInDirectHandle: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ObjectRetainedInDirectHandle() {
    CcTest::ctor(
        register_test_ObjectRetainedInDirectHandle.p(),
        Some(TestObjectRetainedInDirectHandle),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ObjectRetainedInDirectHandle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ObjectRetainedInDirectHandle.p());
}

pub unsafe fn TestAllocationTrackerConsStringScriptSource() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let factory = crate::src::execution::isolate::Isolate::factory(i_isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let part1: *const i8 = c"function allocateOnHeap() {\n".as_ptr();
    let part2: *const i8 = c"  return new Array(10000);\n}\nallocateOnHeap;".as_ptr();
    let mut full_source = rt::room!(string);
    {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), part1, rt::zeroed!(allocator_i8));
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut full_source, t_1.live(), part2);
    }
    let _full_source = rt::guard(&raw mut full_source);
    let fn_: Local_Function = CompileRun(string::c_str(&raw const full_source)).As_Function();
    // Make sure the function is compiled, since compiling it would flatten the
    // source again.
    MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
        Local_Function::op_arrow(&raw const fn_),
        LocalContext::local(&raw const env),
        Local_Value::new_Object(Context::Global(LocalContext::op_arrow(&raw mut env))),
        0,
        std::ptr::null_mut::<Local_Value>(),
    ));
    // Replace the script source with an equivalent non-flat ConsString.
    let function = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const fn_), false),
        SourceLocation::CurrentIfDebug(),
    );
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        i_isolate,
    );
    let cons_source = DirectHandle_String_::new_String_(
        FactoryBase_Factory::NewConsString_Handle(
            factory as *mut FactoryBase_Factory,
            FactoryBase_Factory::NewStringFromAsciiChecked(
                factory as *mut FactoryBase_Factory,
                part1,
                allocation_type::kYoung,
            ),
            FactoryBase_Factory::NewStringFromAsciiChecked(
                factory as *mut FactoryBase_Factory,
                part2,
                allocation_type::kYoung,
            ),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    crate::src::objects::script::Script::set_source(
        script.op_arrow().op_arrow().op_arrow(),
        Tagged_Union_String__Undefined::new_String_(cons_source.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    rt::check!(
        !crate::src::objects::string::String_::IsFlat(cons_source.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!cons_source->IsFlat()"
    );
    rt::check!(
        !crate::src::objects::script::Script::has_line_ends(script.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!script->has_line_ends()"
    );
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    HeapProfiler::StartTrackingHeapObjects(heap_profiler, true);
    MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
        Local_Function::op_arrow(&raw const fn_),
        LocalContext::local(&raw const env),
        Local_Value::new_Object(Context::Global(LocalContext::op_arrow(&raw mut env))),
        0,
        std::ptr::null_mut::<Local_Value>(),
    ));
    HeapProfiler::StopTrackingHeapObjects(heap_profiler);
}

pub static register_test_AllocationTrackerConsStringScriptSource: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AllocationTrackerConsStringScriptSource() {
    CcTest::ctor(
        register_test_AllocationTrackerConsStringScriptSource.p(),
        Some(TestAllocationTrackerConsStringScriptSource),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AllocationTrackerConsStringScriptSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_AllocationTrackerConsStringScriptSource.p());
}

pub unsafe fn TestHeapSnapshotWithWasmInstance() {
    let mut env2 = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env2,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env2 = rt::guard(&raw mut env2);
    let isolate = LocalContext::isolate(&raw const env2);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let heap_profiler = Isolate::GetHeapProfiler(isolate);
    let mut zone = rt::room!(Zone);
    Zone::ctor(
        &raw mut zone,
        crate::src::execution::isolate::Isolate::allocator(i_isolate),
        c"TestHeapSnapshotWithWasmInstance".as_ptr(),
    );
    let _zone = rt::guard(&raw mut zone);
    let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
    rt::large!(module_builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(module_builder, &raw mut zone);
    let _module_builder = rt::guard(module_builder);
    WasmModuleBuilder::WriteTo(module_builder, &raw mut buffer);
    let context = Isolate::GetCurrentContext(isolate);
    // Get the "WebAssembly.Module" and "WebAssembly.Instance" functions.
    let get_property = TestHeapSnapshotWithWasmInstance_Lambda_5317 { context, isolate };
    let wasm_class = TestHeapSnapshotWithWasmInstance_Lambda_5317::call(
        &raw const get_property,
        Context::Global(Local_Context::op_arrow(&raw const context)),
        c"WebAssembly".as_ptr(),
    );
    let module_class =
        TestHeapSnapshotWithWasmInstance_Lambda_5317::call(&raw const get_property, wasm_class, c"Module".as_ptr());
    let instance_class =
        TestHeapSnapshotWithWasmInstance_Lambda_5317::call(&raw const get_property, wasm_class, c"Instance".as_ptr());
    // Create an arraybuffer with the wire bytes.
    let buf = ArrayBuffer::New_usize(
        isolate,
        ZoneBuffer::size(&raw const buffer),
        backing_store_initialization_mode::kZeroInitialized,
    );
    rt::memcpy(
        BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const buf) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
        ZoneBuffer::data(&raw const buffer) as *const rt::c_void,
        ZoneBuffer::size(&raw const buffer),
    );
    // Now call the "WebAssembly.Module" function with the array buffer.
    let mut module_args: [Local_Value; 1] = [Local_Value::new_ArrayBuffer(buf)];
    let module_object = MaybeLocal_Value::ToLocalChecked(&mut Object::CallAsConstructor(
        Local_Object::op_arrow(&raw const module_class),
        context,
        size_of::<[i8; 1]>() as i32,
        &raw mut module_args as *mut Local_Value,
    ));
    let set_property = TestHeapSnapshotWithWasmInstance_Lambda_5340 { context, isolate };
    // Store the module as global "module".
    TestHeapSnapshotWithWasmInstance_Lambda_5340::call(
        &raw const set_property,
        Context::Global(Local_Context::op_arrow(&raw const context)),
        c"module".as_ptr(),
        module_object,
    );
    // Create a Wasm instance by calling "WebAssembly.Instance" with the module.
    let mut instance_args: [Local_Value; 1] = [module_object];
    let instance_object = MaybeLocal_Value::ToLocalChecked(&mut Object::CallAsConstructor(
        Local_Object::op_arrow(&raw const instance_class),
        context,
        size_of::<[i8; 1]>() as i32,
        &raw mut instance_args as *mut Local_Value,
    ));
    // Store the instance object as global "instance".
    TestHeapSnapshotWithWasmInstance_Lambda_5340::call(
        &raw const set_property,
        Context::Global(Local_Context::op_arrow(&raw const context)),
        c"instance".as_ptr(),
        instance_object,
    );
    // Now take a snapshot and check the representation of the Wasm objects.
    let snapshot = HeapProfiler::TakeHeapSnapshot(heap_profiler, &HeapProfiler_HeapSnapshotOptions::new());
    rt::check!(ValidateSnapshot(snapshot, 3), V8_Fatal, c"ValidateSnapshot(snapshot)");
    let global = GetGlobalObject(snapshot, true);
    // Check the properties of the global "instance" (adapt this when fields are
    // added or removed).
    let instance_node =
        GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"instance".as_ptr());
    rt::check!(!instance_node.is_null(), V8_Fatal, c"(instance_node) != nullptr");
    {
        rt::large_temp!(t_1, [string; 5]);
        let a_2 = t_1.p() as *mut string;
        string::ctor_0(a_2, c"__proto__".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_2.add(1), c"exports".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_2.add(2), c"map".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_2.add(3), c"module_object".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_2.add(4), c"trusted_data".as_ptr(), rt::zeroed!(allocator_i8));
        CheckProperties(
            isolate,
            instance_node,
            initializer_list_string { __begin_: t_1.live() as *const string, __size_: 5 },
        );
    }
    // Check the properties of the WasmTrustedInstanceData.
    let trusted_instance_data_node = GetProperty(
        isolate,
        instance_node,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"trusted_data".as_ptr(),
    );
    rt::check!(!trusted_instance_data_node.is_null(), V8_Fatal, c"(trusted_instance_data_node) != nullptr");
    {
        rt::large_temp!(t_3, [string; 10]);
        let a_4 = t_3.p() as *mut string;
        string::ctor_0(a_4, c"data_segments".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(1), c"dispatch_table0".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(2), c"dispatch_table_for_imports".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(3), c"dispatch_tables".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(4), c"instance_object".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(5), c"managed_native_module".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(6), c"map".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(7), c"memory_bases_and_sizes".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(8), c"native_context".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_4.add(9), c"shared_memory_backing_stores".as_ptr(), rt::zeroed!(allocator_i8));
        CheckProperties(
            isolate,
            trusted_instance_data_node,
            initializer_list_string { __begin_: t_3.live() as *const string, __size_: 10 },
        );
    }
    // "module_object" should be the same as the global "module".
    let module_node =
        GetProperty(isolate, global, crate::include::v8_profiler::HeapGraphEdge::kProperty, c"module".as_ptr());
    rt::check!(!module_node.is_null(), V8_Fatal, c"(module_node) != nullptr");
    let _cmp = CmpEQImpl_4d6a(
        module_node,
        GetProperty(
            isolate,
            instance_node,
            crate::include::v8_profiler::HeapGraphEdge::kInternal,
            c"module_object".as_ptr(),
        ),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"module_node == GetProperty(isolate, instance_node, v8::HeapGraphEdge::kInternal, \"module_object\")"
    );
    // Check that all properties of the WasmModuleObject are there (adapt this
    // when fields are added or removed).
    {
        rt::temp!(t_5, [string; 4]);
        let a_6 = t_5.p() as *mut string;
        string::ctor_0(a_6, c"__proto__".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_6.add(1), c"managed_native_module".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_6.add(2), c"map".as_ptr(), rt::zeroed!(allocator_i8));
        string::ctor_0(a_6.add(3), c"script".as_ptr(), rt::zeroed!(allocator_i8));
        CheckProperties(
            isolate,
            module_node,
            initializer_list_string { __begin_: t_5.live() as *const string, __size_: 4 },
        );
    }
    // Check the "managed_native_module" specifically. It should say
    // "CppGCManaged<wasm::NativeModule>" and should have a reasonable size.
    let managed_node = GetProperty(
        isolate,
        module_node,
        crate::include::v8_profiler::HeapGraphEdge::kInternal,
        c"managed_native_module".as_ptr(),
    );
    rt::check!(!managed_node.is_null(), V8_Fatal, c"(managed_node) != nullptr");
    let mut managed_name = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut managed_name,
        isolate,
        Local_Value::new_String_(HeapGraphNode::GetName(managed_node)),
    );
    let _managed_name = rt::guard(&raw mut managed_name);
    let _cmp = CmpEQImpl_string_view_ref_string_view_ref(
        string_view { __data_: c"system / CppGCManaged (WasmNativeModule)".as_ptr(), __size_: 40 },
        string_view::__Cr_new_i8_ptr_1bb49(String__Utf8Value::op_deref(&raw mut managed_name)),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"std::string_view{\"system / CppGCManaged (WasmNativeModule)\"} == std::string_view{*managed_name}"
    );
    let _cmp = CmpLEImpl_i32_usize(500, HeapGraphNode::GetShallowSize(managed_node));
    rt::check!(_cmp, V8_Fatal, c"500 <= managed_node->GetShallowSize()");
}

pub static register_test_HeapSnapshotWithWasmInstance: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HeapSnapshotWithWasmInstance() {
    CcTest::ctor(
        register_test_HeapSnapshotWithWasmInstance.p(),
        Some(TestHeapSnapshotWithWasmInstance),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotWithWasmInstance".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_HeapSnapshotWithWasmInstance.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotWithWasmInstance_Lambda_5317 {
    pub context: Local_Context,
    pub isolate: *mut Isolate,
}

impl TestHeapSnapshotWithWasmInstance_Lambda_5317 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local_Object, property_name: *const i8) -> Local_Object {
        let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            (*this).isolate,
            property_name,
            new_string_type::kInternalized,
            -1,
        ));
        MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const obj),
            (*this).context,
            Local_Value::new_String_(name),
        ))
        .As_Object()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotWithWasmInstance_Lambda_5340 {
    pub context: Local_Context,
    pub isolate: *mut Isolate,
}

impl TestHeapSnapshotWithWasmInstance_Lambda_5340 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local_Object, property_name: *const i8, value: Local_Value) {
        let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            (*this).isolate,
            property_name,
            new_string_type::kInternalized,
            -1,
        ));
        rt::check!(
            Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&raw const obj),
                (*this).context,
                Local_Value::new_String_(name),
                value
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"obj->Set(context, name, value).FromMaybe(false)"
        );
    }
}
