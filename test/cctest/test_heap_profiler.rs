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
use crate::include::{v8_container, v8_profiler};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, BackingStoreInitializationMode};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, Private, SideEffectType};
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentBase, PersistentHandleVisitor};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, Integer, Name, NewStringType,
    Number, SharedMemoryUsageRecorder, String, Symbol, Utf8Value,
};
use crate::include::v8_profiler::{
    ActivityControl, AllocationProfile, AllocationProfileNode, ControlOption, EmbedderGraph, EmbedderGraphNode,
    EmbedderGraphNodeVtable, HeapGraphNode, HeapGraphNodeType, HeapProfiler, HeapProfilerContextNameResolver,
    HeapSnapshot, HeapSnapshotOptions, HeapSnapshotSerializationFormat, HeapStatsUpdate, OutputStream,
    QueryObjectPredicate, WriteResult,
};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, Module, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::array::array;
use crate::lib::ctype::isalpha;
use crate::lib::deque::{DequeIteratorHeapEntryRef, deque};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrAllocationProfile, UniquePtrAssemblerBuffer, UniquePtrEmbedderGraphBuilderGroup,
    UniquePtrEmbedderGraphNode, UniquePtrI8Array, UniquePtrRegularNode, UniquePtrRootNode, UniquePtrWeakData,
    allocator, eq_x, make_shared, make_shared_2, shared_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseEntrySourceLocation, OptionalMoveBaseScriptOrigin, optional_2};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::span::span;
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::{CharTraitsI8, CharTraitsU16, add_move_move, add_move_str, add_str_move, basic_string, eq, strstr};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::{UnorderedSetU32, UnorderedSetUsize};
use crate::lib::variant::variant_2;
use crate::lib::vector::{
    VectorAllocationProfileAllocation, VectorAllocationProfileNode, VectorAllocationProfileSample,
    VectorAllocationTraceNode, VectorEntrySourceLocation, VectorFunctionInfo, VectorHeapEntry,
    VectorObjectGlobalAllocator, VectorStringAllocator,
};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, PointerTemplateHashMapImpl,
    TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::{
    check, check_2, check_4, check_eq, check_eq_2, check_eq_3, check_eq_4, check_ge, check_ge_2, check_ge_3, check_gt,
    check_gt_3, check_gt_4, check_le_2, check_lt_2, check_ne, check_ne_4, check_not_null, check_null, cmp_eq_impl_13,
    cmp_eq_impl_3, cmp_eq_impl_i32, cmp_eq_impl_i32_usize, cmp_eq_impl_local, cmp_eq_impl_ptr_ptr_4, cmp_eq_impl_usize,
    cmp_eq_impl_void, cmp_ge_impl_i32_usize, cmp_gt_impl_lhs_i32, cmp_le_impl_i32_2, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize_2;
use crate::src::base::platform::platform::OS;
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_initializer_list};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType, TAGGED_SIZE};
use crate::src::copies::base::logging::{
    cmp_gt_impl_lhs_u32, cmp_gt_impl_lhs_usize, cmp_lt_impl_i32_u32, cmp_lt_impl_lhs_u32_2, cmp_ne_impl_isize,
};
use crate::src::copies::lib::algorithm::sort_string;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagList, FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::normal_page::NormalPage;
use crate::src::numbers::conversions::int_to_string_view;
use crate::src::objects::{contexts, fixed_array, objects, script, string};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{ContextField, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::TaggedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_code_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Null;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedObject, TaggedStringUnion};
use crate::src::objects::union::Union;
use crate::src::profiler::{heap_profiler, heap_snapshot_generator, sampling_heap_profiler};
use crate::src::profiler::allocation_tracker::{
    AddressToTraceMap, AllocationTraceNode, AllocationTraceTree, AllocationTracker,
};
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl, EntrySourceLocation, ExternalStringRecorder, HeapEntry, HeapGraphEdge, HeapGraphEdgeType,
    V8HeapExplorer,
};
use crate::src::utils::ostreams::print_collection;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CC_TEST_ISOLATE, CcTest, LocalContext, compile_run_str, v8_num, v8_str};
use crate::test_::cctest::copies::src::base::logging::{
    cmp_eq_impl_heap_graph_edge_type, cmp_eq_impl_heap_graph_node_type, cmp_eq_impl_string_view,
    cmp_ne_impl_lhs_heap_snapshot,
};
use crate::test_::cctest::copies::src::utils::ostreams::{print_string_string_ptr, print_string_string_ptr___wrap_iter};
use crate::test_::cctest::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, force_evacuation_candidate, invoke_major_gc,
    invoke_memory_reducing_major_gcs, invoke_minor_gc,
};
use crate::test_::cctest::jsonstream_helper::{OneByteResource, TestJSONStream};
use crate::test_::common::copies::src::base::logging::cmp_ge_impl;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_string_2, cmp_lt_impl};
use crate::third_party::libc__::src::src::string::to_string_u32;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedEntriesDetector {
    pub has_a2: bool,
    pub has_b2: bool,
    pub has_c2: bool,
}

impl NamedEntriesDetector {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_a2: false, has_b2: false, has_c2: false } }

    #[inline]
    pub unsafe fn check_entry(this: *mut Self, entry: *mut HeapEntry) {
        if strcmp(HeapEntry::name(entry), c"A2".as_ptr()) == 0 {
            (*this).has_a2 = true;
        }
        if strcmp(HeapEntry::name(entry), c"B2".as_ptr()) == 0 {
            (*this).has_b2 = true;
        }
        if strcmp(HeapEntry::name(entry), c"C2".as_ptr()) == 0 {
            (*this).has_c2 = true;
        }
    }

    #[inline]
    pub unsafe fn check_all_reachables(this: *mut Self, root: *mut HeapEntry) {
        rt::object!(
            visited = PointerTemplateHashMapImpl::<
                DefaultAllocationPolicy,
                TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
            >::construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy))
        );
        rt::scoped!(VectorHeapEntry, list = VectorHeapEntry::new());
        VectorHeapEntry::push_back(&raw mut list, root);
        Self::check_entry(this, root);
        while !VectorHeapEntry::empty(&raw const list) {
            let heap_entry = *VectorHeapEntry::back(&raw mut list);
            VectorHeapEntry::pop_back(&raw mut list);
            let mut i: i32 = 0;
            while i < HeapEntry::children_count(heap_entry) {
                'next: {
                    let edge = HeapEntry::child(heap_entry, i);
                    if matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Shortcut) {
                        break 'next;
                    }
                    let child = HeapGraphEdge::to(edge);
                    let entry =
                        TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
                            visited as *mut TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
                            &(child as *mut rt::c_void),
                            child as usize as u32,
                        );
                    if !(*entry).value.is_null() {
                        break 'next;
                    }
                    (*entry).value = 1usize as *mut rt::c_void;
                    VectorHeapEntry::push_back(&raw mut list, child);
                    Self::check_entry(this, child);
                }
                i += 1;
            }
        }
    }
}

pub unsafe fn get_name(node: *const HeapGraphNode) -> *const i8 { HeapEntry::name(node as *const HeapEntry) }

pub unsafe fn get_name_heap_graph_edge(edge: *const v8_profiler::HeapGraphEdge) -> *const i8 {
    HeapGraphEdge::name(edge as *const HeapGraphEdge)
}

pub unsafe fn get_size(node: *const HeapGraphNode) -> usize { HeapEntry::self_size(node as *const HeapEntry) }

pub unsafe fn get_child_by_name(node: *const HeapGraphNode, name: *const i8) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(node);
    while i < count {
        let child = v8_profiler::HeapGraphEdge::get_to_node(HeapGraphNode::get_child(node, i));
        if strcmp(name, get_name(child)) == 0 {
            return child;
        }
        i += 1;
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn get_child_by_edge_name(node: *const HeapGraphNode, name: *const i8) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(node);
    while i < count {
        let edge = HeapGraphNode::get_child(node, i);
        if strcmp(name, get_name_heap_graph_edge(edge)) == 0 {
            return v8_profiler::HeapGraphEdge::get_to_node(edge);
        }
        i += 1;
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn get_edge_by_child_name(node: *const HeapGraphNode, name: *const i8) -> *const v8_profiler::HeapGraphEdge {
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(node);
    while i < count {
        let edge = HeapGraphNode::get_child(node, i);
        let child = v8_profiler::HeapGraphEdge::get_to_node(edge);
        if strcmp(name, get_name(child)) == 0 {
            return edge;
        }
        i += 1;
    }
    std::ptr::null::<v8_profiler::HeapGraphEdge>()
}

pub unsafe fn get_root_child(snapshot: *const HeapSnapshot, name: *const i8) -> *const HeapGraphNode {
    get_child_by_name(HeapSnapshot::get_root(snapshot), name)
}

pub unsafe fn get_native_context(snapshot: *const HeapSnapshot) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    while i < HeapSnapshot::get_nodes_count(snapshot) {
        {
            let node = HeapSnapshot::get_node(snapshot, i);
            rt::object!(
                basic_string<i8>,
                expected_name_prefix = <basic_string<i8>>::construct_with_s(
                    c"system / NativeContext".as_ptr(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::object!(
                basic_string<i8>,
                node_name = <basic_string<i8>>::construct_with_s(get_name(node), rt::zeroed!(allocator<i8>))
            );
            if {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), node_name, 0, <basic_string<i8>>::length(expected_name_prefix));
                eq(t.live(), expected_name_prefix)
            } {
                return node;
            }
        }
        i += 1;
    }
    check!(false, c"false");
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn get_global_object(snapshot: *const HeapSnapshot, check_global_name: bool) -> *const HeapGraphNode {
    let native_context = get_native_context(snapshot);
    let global_obj = get_child_by_edge_name(native_context, c"global_object".as_ptr());
    check_not_null!(global_obj, c"(global_obj) != nullptr");
    if check_global_name {
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::substr(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), get_name(global_obj), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    0,
                    6,
                );
                t_2.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"Object\") == std::string(GetName(global_obj)).substr(0, 6)");
    }
    global_obj
}

pub unsafe fn get_location(
    s: *const HeapSnapshot,
    node: *const HeapGraphNode,
) -> optional_2<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation> {
    let snapshot = s as *const heap_snapshot_generator::HeapSnapshot;
    let locations = heap_snapshot_generator::HeapSnapshot::locations(snapshot);
    let entry = node as *const HeapEntry;
    for loc in rt::each(
        VectorEntrySourceLocation::begin_const(locations).__i,
        VectorEntrySourceLocation::end_const(locations).__i,
    ) {
        if (*loc).entry_index == HeapEntry::index(entry) {
            return optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::from_v_entry_source_location(loc);
        }
    }
    optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::new()
}

pub unsafe fn get_property(
    isolate: *mut Isolate,
    node: *const HeapGraphNode,
    type_: v8_profiler::HeapGraphEdgeType,
    name: *const i8,
) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(node);
    while i < count {
        {
            let prop = HeapGraphNode::get_child(node, i);
            rt::object!(prop_name = Utf8Value::construct(isolate, v8_profiler::HeapGraphEdge::get_name(prop)));
            if v8_profiler::HeapGraphEdge::get_type(prop) == type_ && strcmp(name, Utf8Value::deref(prop_name)) == 0 {
                return v8_profiler::HeapGraphEdge::get_to_node(prop);
            }
        }
        i += 1;
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn find_ephemeron_edge(
    isolate: *mut Isolate,
    table: *const HeapGraphNode,
    key: *const HeapGraphNode,
) -> *const v8_profiler::HeapGraphEdge {
    rt::object!(key_name = Utf8Value::construct(isolate, Local::<Value>::from_local(HeapGraphNode::get_name(key))));
    let mut prefix = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        add_move_move(
            t_5.p(),
            {
                add_move_str(
                    t_2.p(),
                    {
                        add_str_move(t_3.p(), c"part of key (".as_ptr(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                Utf8Value::deref(key_name),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_3.live()
                    },
                    c" @".as_ptr(),
                );
                t_2.live()
            },
            {
                to_string_u32(t_4.p(), HeapGraphNode::get_id(key));
                t_4.live()
            },
        );
        add_move_str(&raw mut prefix, t_5.live(), c") -> value (".as_ptr());
    }
    let _prefix = rt::guard(&raw mut prefix);
    let mut suffix = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_str_move(t_2.p(), c") pair in WeakMap (table @".as_ptr(), {
            to_string_u32(t.p(), HeapGraphNode::get_id(table));
            t.live()
        });
        add_move_str(&raw mut suffix, t_2.live(), c")".as_ptr());
    }
    let _suffix = rt::guard(&raw mut suffix);
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(table);
    while i < count {
        'next: {
            let prop = HeapGraphNode::get_child(table, i);
            if !matches!(v8_profiler::HeapGraphEdge::get_type(prop), v8_profiler::HeapGraphEdgeType::Internal) {
                break 'next;
            }
            rt::object!(name = Utf8Value::construct(isolate, v8_profiler::HeapGraphEdge::get_name(prop)));
            rt::object!(
                basic_string<i8>,
                name_str = <basic_string<i8>>::construct_with_s(Utf8Value::deref(name), rt::zeroed!(allocator<i8>))
            );
            if <basic_string<i8>>::find(name_str, &raw const prefix, 0) != usize::MAX
                && <basic_string<i8>>::find(name_str, &raw const suffix, 0) != usize::MAX
            {
                return prop;
            }
        }
        i += 1;
    }
    std::ptr::null::<v8_profiler::HeapGraphEdge>()
}

// The following functions are not Wasm-specific, but are only used in a
// Wasm-specific test. As long as this is the case we only define them if Wasm
// is enabled to avoid warnings about unused functions.

pub unsafe fn get_properties(ret: *mut VectorStringAllocator, isolate: *mut Isolate, node: *const HeapGraphNode) {
    let num_children = HeapGraphNode::get_children_count(node);
    VectorStringAllocator::construct(ret, num_children as usize);
    let _properties = rt::guard(ret);
    for i in 0..num_children {
        let prop = HeapGraphNode::get_child(node, i);
        rt::object!(prop_name = Utf8Value::construct(isolate, v8_profiler::HeapGraphEdge::get_name(prop)));
        <basic_string<i8>>::assign_str_2(VectorStringAllocator::index(ret, i as usize), Utf8Value::deref(prop_name));
    }
    sort_string(VectorStringAllocator::begin(ret), VectorStringAllocator::end(ret));
    core::mem::forget(_properties);
}

pub unsafe fn check_properties(
    isolate: *mut Isolate,
    node: *const HeapGraphNode,
    expected_properties: initializer_list<basic_string<i8>>,
) {
    rt::object!(VectorStringAllocator, properties = get_properties(isolate, node));
    if vector_of::<VectorStringAllocator, basic_string<i8>>(properties)
        .eq_string(vector_of_initializer_list::<basic_string<i8>>(expected_properties))
    {
        return;
    }
    rt::object!(full_error = basic_ostringstream::construct());
    print_str(
        print_string_string_ptr(
            print_str(full_error as *mut basic_ostream, c"Expected properties: ".as_ptr()),
            &print_collection::<
                initializer_list<basic_string<i8>>,
                *const basic_string<i8>,
                initializer_list<basic_string<i8>>,
            >(expected_properties),
        ),
        c"\n".as_ptr(),
    );
    print_str(
        print_string_string_ptr___wrap_iter(
            print_str(full_error as *mut basic_ostream, c"Found properties:    ".as_ptr()),
            &print_collection::<
                *const VectorStringAllocator,
                __wrap_iter<*const basic_string<i8>>,
                VectorStringAllocator,
            >(properties),
        ),
        c"\n".as_ptr(),
    );
    {
        rt::temp!(t, basic_string<i8>);
        OS::print_error(
            c"%s\n".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str({
                basic_ostringstream::str(t.p(), full_error);
                t.live()
            })),
        );
    }
    fatal!(c"Mismatch in properties")
}

pub unsafe fn has_string(isolate: *mut Isolate, node: *const HeapGraphNode, contents: *const i8) -> bool {
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(node);
    while i < count {
        let prop = HeapGraphNode::get_child(node, i);
        let dest_node = v8_profiler::HeapGraphEdge::get_to_node(prop);
        if matches!(HeapGraphNode::get_type(dest_node), HeapGraphNodeType::String) {
            rt::object!(
                node_name =
                    Utf8Value::construct(isolate, Local::<Value>::from_local(HeapGraphNode::get_name(dest_node)))
            );
            if strcmp(contents, Utf8Value::deref(node_name)) == 0 {
                return true;
            }
        }
        i += 1;
    }
    false
}

pub unsafe fn ensure_no_uninstrumented_internals(isolate: *mut Isolate, node: *const HeapGraphNode) {
    for i in 0..20i32 {
        rt::local!(buffer, array<i8, 10>);
        let str_ = int_to_string_view(i, Vector::<i8>::from_array::<10>(buffer));
        // GetProperty requires a null-terminated string.
        let internal: *const HeapGraphNode = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), str_, rt::zeroed!(allocator<i8>));
            get_property(isolate, node, v8_profiler::HeapGraphEdgeType::Internal, <basic_string<i8>>::c_str(t.live()))
        };
        check!(internal.is_null(), c"!internal");
    }
}

/// Check that snapshot has no unretained entries except root.
pub unsafe fn validate_snapshot(snapshot: *const HeapSnapshot, depth: i32) -> bool {
    let heap_snapshot = snapshot as *mut heap_snapshot_generator::HeapSnapshot;
    rt::object!(
        visited = PointerTemplateHashMapImpl::<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >::construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy))
    );
    let edges = heap_snapshot_generator::HeapSnapshot::edges(heap_snapshot);
    let mut i: usize = 0;
    while i < deque::<HeapGraphEdge>::size(edges) {
        let entry = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            visited as *mut TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
            &(HeapGraphEdge::to(deque::<HeapGraphEdge>::index::<21>(edges, i)) as *mut rt::c_void),
            HeapGraphEdge::to(deque::<HeapGraphEdge>::index::<21>(edges, i)) as usize as u32,
        );
        let ref_count = (*entry).value as usize as u32;
        (*entry).value = ref_count.wrapping_add(1) as usize as *mut rt::c_void;
        i += 1;
    }
    let mut unretained_entries_count: u32 = 0;
    let entries = heap_snapshot_generator::HeapSnapshot::entries(heap_snapshot);
    let mut begin = deque::<HeapEntry>::begin::<12>(entries);
    let end = deque::<HeapEntry>::end::<12>(entries);
    while !crate::lib::deque::eq::<HeapEntry>(begin, end) {
        let entry = begin.deref();
        let map_entry = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            visited as *const TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
            &(entry as *mut rt::c_void),
            entry as usize as u32,
        );
        if map_entry.is_null() && HeapEntry::id(entry) != 1 {
            HeapEntry::print(entry, c"entry with no retainer".as_ptr(), rt::EMPTY.as_ptr(), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        DequeIteratorHeapEntryRef::inc::<12>(&raw mut begin);
    }
    unretained_entries_count == 0
}

pub unsafe fn ends_with(a: *const i8, b: *const i8) -> bool {
    let length_a: usize = rt::strlen(a);
    let length_b: usize = rt::strlen(b);
    length_a >= length_b && strcmp(a.add(length_a).offset((length_b as isize).wrapping_neg()), b) == 0
}

pub unsafe fn test_heap_snapshot() {
    rt::object!(
        env2 = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env2)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env2));
    compile_run_str(c"function A2() {}\nfunction B2(x) { return function() { return typeof x; }; }\nfunction C2(x) { this.x1 = x; this.x2 = x; this[1] = x; }\nvar a2 = new A2();\nvar b2_1 = new B2(a2), b2_2 = new B2(a2);\nvar c2 = new C2(a2);".as_ptr());
    let snapshot_env2 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot_env2, 3), c"ValidateSnapshot(snapshot_env2)");
    let global_env2 = get_global_object(snapshot_env2, true);
    // Verify, that JS global object of env2 has '..2' properties.
    let a2_node = get_property(
        LocalContext::isolate(env2),
        global_env2,
        v8_profiler::HeapGraphEdgeType::Property,
        c"a2".as_ptr(),
    );
    check_2!(a2_node, c"a2_node");
    check_2!(
        get_property(
            LocalContext::isolate(env2),
            global_env2,
            v8_profiler::HeapGraphEdgeType::Property,
            c"b2_1".as_ptr()
        ),
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"b2_1\")"
    );
    check_2!(
        get_property(
            LocalContext::isolate(env2),
            global_env2,
            v8_profiler::HeapGraphEdgeType::Property,
            c"b2_2".as_ptr()
        ),
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"b2_2\")"
    );
    check_2!(
        get_property(
            LocalContext::isolate(env2),
            global_env2,
            v8_profiler::HeapGraphEdgeType::Property,
            c"c2".as_ptr()
        ),
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"c2\")"
    );
    let mut det = NamedEntriesDetector::new();
    NamedEntriesDetector::check_all_reachables(&raw mut det, global_env2 as *mut HeapEntry);
    check!(det.has_a2, c"det.has_A2");
    check!(det.has_b2, c"det.has_B2");
    check!(det.has_c2, c"det.has_C2");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT.p(),
        Some(test_heap_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT.p());
}

pub unsafe fn test_heap_snapshot_locations() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function X(a) { return function() { return a; } }\nfunction* getid() { yield 1; }\nclass A {}\nvar x = X(1);\nvar g = getid();\nvar o = new A();".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let x = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"x".as_ptr());
    check_2!(x, c"x");
    let mut x_loc = get_location(snapshot, x);
    rt::check!(
        optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::to_bool_4(&raw const x_loc),
        v8_fatal,
        c"x_loc"
    );
    check_eq!(
        0,
        (*optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::arrow_mut_4(&raw mut x_loc)).line,
        c"0 == x_loc->line"
    );
    check_eq!(
        31,
        (*optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::arrow_mut_4(&raw mut x_loc)).col,
        c"31 == x_loc->col"
    );
    let g = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"g".as_ptr());
    check_2!(x, c"x");
    let mut g_loc = get_location(snapshot, g);
    rt::check!(
        optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::to_bool_4(&raw const g_loc),
        v8_fatal,
        c"g_loc"
    );
    check_eq!(
        1,
        (*optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::arrow_mut_4(&raw mut g_loc)).line,
        c"1 == g_loc->line"
    );
    check_eq!(
        15,
        (*optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::arrow_mut_4(&raw mut g_loc)).col,
        c"15 == g_loc->col"
    );
    let o = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"o".as_ptr());
    check_2!(x, c"x");
    let mut o_loc = get_location(snapshot, o);
    rt::check!(
        optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::to_bool_4(&raw const o_loc),
        v8_fatal,
        c"o_loc"
    );
    check_eq!(
        2,
        (*optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::arrow_mut_4(&raw mut o_loc)).line,
        c"2 == o_loc->line"
    );
    check_eq!(
        0,
        (*optional_2::<EntrySourceLocation, OptionalMoveBaseEntrySourceLocation>::arrow_mut_4(&raw mut o_loc)).col,
        c"0 == o_loc->col"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_LOCATIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_locations() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_LOCATIONS.p(),
        Some(test_heap_snapshot_locations),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotLocations".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_LOCATIONS.p());
}

pub unsafe fn test_heap_snapshot_object_sizes() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    //   -a-> X1 --a
    // x -b-> X2 <-|
    compile_run_str(c"function X(a, b) { this.a = a; this.b = b; }\nx = new X(new X(), new X());\ndummy = new X();\n(function() { x.a.a = x.b; })();".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let x = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"x".as_ptr());
    check_2!(x, c"x");
    let x1 = get_property(LocalContext::isolate(env), x, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(x1, c"x1");
    let x2 = get_property(LocalContext::isolate(env), x, v8_profiler::HeapGraphEdgeType::Property, c"b".as_ptr());
    check_2!(x2, c"x2");
    // Test sizes.
    check_ne!(0, HeapGraphNode::get_shallow_size(x) as i32, c"0 != static_cast<int>(x->GetShallowSize())");
    check_ne!(0, HeapGraphNode::get_shallow_size(x1) as i32, c"0 != static_cast<int>(x1->GetShallowSize())");
    check_ne!(0, HeapGraphNode::get_shallow_size(x2) as i32, c"0 != static_cast<int>(x2->GetShallowSize())");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_OBJECT_SIZES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_object_sizes() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_OBJECT_SIZES.p(),
        Some(test_heap_snapshot_object_sizes),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotObjectSizes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_OBJECT_SIZES.p());
}

pub unsafe fn test_bound_function_in_snapshot() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function myFunction(a, b) { this.a = a; this.b = b; }\nfunction AAAAA() {}\nboundFunction = myFunction.bind(new AAAAA(), 20, new Number(12)); \n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let f = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"boundFunction".as_ptr(),
    );
    check_2!(f, c"f");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"native_bind".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(f))
        )),
        c"v8_str(\"native_bind\")->Equals(env.local(), f->GetName()).FromJust()"
    );
    let bindings =
        get_property(LocalContext::isolate(env), f, v8_profiler::HeapGraphEdgeType::Internal, c"bindings".as_ptr());
    check_2!(bindings, c"bindings");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Array, HeapGraphNode::get_type(bindings));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == bindings->GetType()");
    check_eq!(1, HeapGraphNode::get_children_count(bindings), c"1 == bindings->GetChildrenCount()");
    let bound_this =
        get_property(LocalContext::isolate(env), f, v8_profiler::HeapGraphEdgeType::Internal, c"bound_this".as_ptr());
    check_2!(bound_this, c"bound_this");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(bound_this));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == bound_this->GetType()");
    let bound_function = get_property(
        LocalContext::isolate(env),
        f,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"bound_function".as_ptr(),
    );
    check_2!(bound_function, c"bound_function");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Closure, HeapGraphNode::get_type(bound_function));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == bound_function->GetType()");
    let bound_argument = get_property(
        LocalContext::isolate(env),
        f,
        v8_profiler::HeapGraphEdgeType::Shortcut,
        c"bound_argument_1".as_ptr(),
    );
    check_2!(bound_argument, c"bound_argument");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(bound_argument));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == bound_argument->GetType()");
}

pub static REGISTER_TEST_BOUND_FUNCTION_IN_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bound_function_in_snapshot() {
    CcTest::construct(
        REGISTER_TEST_BOUND_FUNCTION_IN_SNAPSHOT.p(),
        Some(test_bound_function_in_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"BoundFunctionInSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BOUND_FUNCTION_IN_SNAPSHOT.p());
}

pub unsafe fn test_heap_snapshot_entry_children() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function A() { }\na = new A;".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(global);
    while i < count {
        let prop = HeapGraphNode::get_child(global, i);
        let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(global, v8_profiler::HeapGraphEdge::get_from_node(prop));
        rt::check!(_cmp, v8_fatal, c"global == prop->GetFromNode()");
        i += 1;
    }
    let a = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a, c"a");
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(a);
    while i < count {
        let prop = HeapGraphNode::get_child(a, i);
        let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(a, v8_profiler::HeapGraphEdge::get_from_node(prop));
        rt::check!(_cmp, v8_fatal, c"a == prop->GetFromNode()");
        i += 1;
    }
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_ENTRY_CHILDREN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_entry_children() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_ENTRY_CHILDREN.p(),
        Some(test_heap_snapshot_entry_children),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotEntryChildren".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_ENTRY_CHILDREN.p());
}

pub unsafe fn test_heap_snapshot_code_objects() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function lazy(x) { return x - 1; }\nfunction compiled(x) { ()=>x; return x + 1; }\nvar anonymous = (function() { return function() { return 0; } })();\ncompiled(1)".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let compiled = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"compiled".as_ptr(),
    );
    check_2!(compiled, c"compiled");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Closure, HeapGraphNode::get_type(compiled));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == compiled->GetType()");
    let lazy =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"lazy".as_ptr());
    check_2!(lazy, c"lazy");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Closure, HeapGraphNode::get_type(lazy));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == lazy->GetType()");
    let anonymous = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"anonymous".as_ptr(),
    );
    check_2!(anonymous, c"anonymous");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Closure, HeapGraphNode::get_type(anonymous));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == anonymous->GetType()");
    rt::object!(
        anonymous_name = Utf8Value::construct(
            LocalContext::isolate(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(anonymous))
        )
    );
    check_eq!(0, strcmp(rt::EMPTY.as_ptr(), Utf8Value::deref(anonymous_name)), c"0 == strcmp(\"\", *anonymous_name)");
    // Find references to shared function info.
    let compiled_sfi = get_property(
        LocalContext::isolate(env),
        compiled,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"shared".as_ptr(),
    );
    check_2!(compiled_sfi, c"compiled_sfi");
    let lazy_sfi =
        get_property(LocalContext::isolate(env), lazy, v8_profiler::HeapGraphEdgeType::Internal, c"shared".as_ptr());
    check_2!(lazy_sfi, c"lazy_sfi");
    // TODO(leszeks): Check that there's bytecode on the compiled function, but
    // not the lazy function.

    // Verify that non-compiled function doesn't contain references to "x"
    // literal, while compiled function does. The scope info is stored in
    // ScopeInfo objects attached to the SharedFunctionInfo.
    let mut compiled_references_x = false;
    let mut lazy_references_x = false;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(compiled_sfi);
    while i < count {
        let prop = HeapGraphNode::get_child(compiled_sfi, i);
        let node = v8_profiler::HeapGraphEdge::get_to_node(prop);
        if matches!(HeapGraphNode::get_type(node), HeapGraphNodeType::Code)
            && strcmp(c"system / ScopeInfo".as_ptr(), get_name(node)) == 0
        {
            if has_string(LocalContext::isolate(env), node, c"x".as_ptr()) {
                compiled_references_x = true;
                break;
            }
        }
        i += 1;
    }
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(lazy_sfi);
    while i < count {
        let prop = HeapGraphNode::get_child(lazy_sfi, i);
        let node = v8_profiler::HeapGraphEdge::get_to_node(prop);
        if matches!(HeapGraphNode::get_type(node), HeapGraphNodeType::Code)
            && strcmp(c"system / ScopeInfo".as_ptr(), get_name(node)) == 0
        {
            if has_string(LocalContext::isolate(env), node, c"x".as_ptr()) {
                lazy_references_x = true;
                break;
            }
        }
        i += 1;
    }
    check!(compiled_references_x, c"compiled_references_x");
    if (*V8_FLAGS.p()).lazy.to_bool() {
        check!(!lazy_references_x, c"!lazy_references_x");
    }
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_CODE_OBJECTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_code_objects() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_CODE_OBJECTS.p(),
        Some(test_heap_snapshot_code_objects),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotCodeObjects".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_CODE_OBJECTS.p());
}

pub unsafe fn test_heap_snapshot_heap_numbers() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"a = 1;    // a is Smi\nb = 2.5;  // b is HeapNumber".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a, c"a");
    check_eq!(1, HeapGraphNode::get_children_count(a), c"1 == a->GetChildrenCount()");
    rt::object!(
        value_a = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(HeapGraphNode::get_name(v8_profiler::HeapGraphEdge::get_to_node(
                HeapGraphNode::get_child(a, 0)
            )))
        )
    );
    check_eq!(0, strcmp(c"1".as_ptr(), Utf8Value::deref(value_a)), c"0 == strcmp(\"1\", *value_a)");
    let b = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"b".as_ptr());
    check_2!(b, c"b");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::HeapNumber, HeapGraphNode::get_type(b));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kHeapNumber == b->GetType()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_heap_numbers() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS.p(),
        Some(test_heap_snapshot_heap_numbers),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotHeapNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS.p());
}

pub unsafe fn test_heap_snapshot_heap_numbers_capture_numeric_value() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"a = 1;    // a is Smi\nb = 2.5;  // b is HeapNumber".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        std::ptr::null_mut::<HeapProfilerContextNameResolver>(),
        true,
        true,
    );
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a, c"a");
    check_eq!(1, HeapGraphNode::get_children_count(a), c"1 == a->GetChildrenCount()");
    rt::object!(
        value_a = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(HeapGraphNode::get_name(v8_profiler::HeapGraphEdge::get_to_node(
                HeapGraphNode::get_child(a, 0)
            )))
        )
    );
    check_eq!(0, strcmp(c"1".as_ptr(), Utf8Value::deref(value_a)), c"0 == strcmp(\"1\", *value_a)");
    let b = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"b".as_ptr());
    check_2!(b, c"b");
    check_eq!(2, HeapGraphNode::get_children_count(b), c"2 == b->GetChildrenCount()");
    rt::object!(
        value_b = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(HeapGraphNode::get_name(v8_profiler::HeapGraphEdge::get_to_node(
                HeapGraphNode::get_child(b, 0)
            )))
        )
    );
    check_eq!(0, strcmp(c"2.5".as_ptr(), Utf8Value::deref(value_b)), c"0 == strcmp(\"2.5\", *value_b)");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS_CAPTURE_NUMERIC_VALUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_heap_numbers_capture_numeric_value() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS_CAPTURE_NUMERIC_VALUE.p(),
        Some(test_heap_snapshot_heap_numbers_capture_numeric_value),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotHeapNumbersCaptureNumericValue".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS_CAPTURE_NUMERIC_VALUE.p());
}

pub unsafe fn test_heap_snapshot_heap_bigints() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"a = 1n;b = Object(BigInt(2))".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a, c"a");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::BigInt, HeapGraphNode::get_type(a));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kBigInt == a->GetType()");
    let b = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"b".as_ptr());
    check_2!(b, c"b");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(b));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == b->GetType()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_HEAP_BIGINTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_heap_bigints() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_HEAP_BIGINTS.p(),
        Some(test_heap_snapshot_heap_bigints),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotHeapBigInts".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_HEAP_BIGINTS.p());
}

pub unsafe fn test_heap_snapshot_sliced_string() {
    if !FlagValues::STRING_SLICES.to_bool() {
        return;
    }
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"parent_string = \"123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.\";child_string = parent_string.slice(100);".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let parent_string = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"parent_string".as_ptr(),
    );
    check_2!(parent_string, c"parent_string");
    let child_string = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"child_string".as_ptr(),
    );
    check_2!(child_string, c"child_string");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::SlicedString, HeapGraphNode::get_type(child_string));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kSlicedString == child_string->GetType()");
    let parent = get_property(
        LocalContext::isolate(env),
        child_string,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"parent".as_ptr(),
    );
    let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(parent_string, parent);
    rt::check!(_cmp, v8_fatal, c"parent_string == parent");
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SLICED_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_sliced_string() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_SLICED_STRING.p(),
        Some(test_heap_snapshot_sliced_string),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotSlicedString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SLICED_STRING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceNotReportingSize {
    pub base: ExternalStringResource,
}

impl StringResourceNotReportingSize {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalStringResource::new() };
        this.base.base.vptr = &raw const STRING_RESOURCE_NOT_REPORTING_SIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalStringResource::destroy(this as *mut ExternalStringResource); }
}

pub static STRING_RESOURCE_NOT_REPORTING_SIZE_STRING: rt::Const<[u16; 35]> =
    rt::Const::new(rt::utf16("external string not reporting size"));

impl StringResourceNotReportingSize {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { STRING_RESOURCE_NOT_REPORTING_SIZE_STRING.p() as *const u16 }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize {
        CharTraitsU16::length(STRING_RESOURCE_NOT_REPORTING_SIZE_STRING.p() as *const u16)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceNotReportingSizeVtable {
    pub destroy: unsafe fn(*mut StringResourceNotReportingSize),
    pub delete: unsafe fn(*mut StringResourceNotReportingSize),
    pub is_cacheable: unsafe fn(*const StringResourceNotReportingSize) -> bool,
    pub unaccount: unsafe fn(*mut StringResourceNotReportingSize, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResourceNotReportingSize) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const StringResourceNotReportingSize, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResourceNotReportingSize),
    pub lock: unsafe fn(*const StringResourceNotReportingSize),
    pub unlock: unsafe fn(*const StringResourceNotReportingSize),
    pub data: unsafe fn(*const StringResourceNotReportingSize) -> *const u16,
    pub length: unsafe fn(*const StringResourceNotReportingSize) -> usize,
}

pub static STRING_RESOURCE_NOT_REPORTING_SIZE_VTABLE: rt::Const<(rt::VTable<StringResourceNotReportingSizeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringResourceNotReportingSizeVtable {
            destroy: StringResourceNotReportingSize::destroy,
            delete: |p0| unsafe {
                StringResourceNotReportingSize::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: StringResourceNotReportingSize::data,
            length: StringResourceNotReportingSize::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceReportingSize {
    pub base: ExternalOneByteStringResource,
}

impl StringResourceReportingSize {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new() };
        this.base.base.vptr = &raw const STRING_RESOURCE_REPORTING_SIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }
}

pub static STRING_RESOURCE_REPORTING_SIZE_STRING: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"external string reporting size"));

impl StringResourceReportingSize {
    pub const MEMORY_USAGE: usize = 5;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { STRING_RESOURCE_REPORTING_SIZE_STRING.p() as *const i8 }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { 30 }

    #[inline]
    pub unsafe fn estimate_memory_usage(this: *const Self) -> usize { Self::MEMORY_USAGE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceReportingSizeVtable {
    pub destroy: unsafe fn(*mut StringResourceReportingSize),
    pub delete: unsafe fn(*mut StringResourceReportingSize),
    pub is_cacheable: unsafe fn(*const StringResourceReportingSize) -> bool,
    pub unaccount: unsafe fn(*mut StringResourceReportingSize, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResourceReportingSize) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const StringResourceReportingSize, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResourceReportingSize),
    pub lock: unsafe fn(*const StringResourceReportingSize),
    pub unlock: unsafe fn(*const StringResourceReportingSize),
    pub data: unsafe fn(*const StringResourceReportingSize) -> *const i8,
    pub length: unsafe fn(*const StringResourceReportingSize) -> usize,
}

pub static STRING_RESOURCE_REPORTING_SIZE_VTABLE: rt::Const<(rt::VTable<StringResourceReportingSizeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringResourceReportingSizeVtable {
            destroy: StringResourceReportingSize::destroy,
            delete: |p0| unsafe {
                StringResourceReportingSize::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: StringResourceReportingSize::estimate_memory_usage,
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: StringResourceReportingSize::data,
            length: StringResourceReportingSize::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceWithSecondaryStorage {
    pub base: ExternalOneByteStringResource,
    pub data: shared_ptr<basic_string<i8>>,
    pub other_data: shared_ptr<usize>,
}

impl StringResourceWithSecondaryStorage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const STRING_RESOURCE_WITH_SECONDARY_STORAGE_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<usize>>::destroy(&raw mut (*this).other_data);
        <shared_ptr<basic_string<i8>>>::destroy(&raw mut (*this).data);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(mut data: shared_ptr<basic_string<i8>>, mut other_data: shared_ptr<usize>) -> Self {
        let _data = rt::guard(&raw mut data);
        let _other_data = rt::guard(&raw mut other_data);
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            data: <shared_ptr<basic_string<i8>>>::new_move(&raw mut data),
            other_data: <shared_ptr<usize>>::new_move(&raw mut other_data),
        };
        this.base.base.vptr = &raw const STRING_RESOURCE_WITH_SECONDARY_STORAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str((*this).data.arrow()) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { <basic_string<i8>>::size((*this).data.arrow()) }

    #[inline]
    pub unsafe fn estimate_memory_usage(this: *const Self) -> usize { size_of::<Self>() }

    #[inline]
    pub unsafe fn estimate_shared_memory_usage(this: *const Self, recorder: *mut SharedMemoryUsageRecorder) {
        ExternalStringRecorder::record_shared_memory_usage(
            recorder as *mut ExternalStringRecorder,
            (*this).data.get() as *const rt::c_void,
            size_of::<basic_string<i8>>().wrapping_add(Self::length(this)),
        );
        if !eq_x::<usize>((*this).other_data, std::ptr::null_mut::<rt::c_void>()) {
            ExternalStringRecorder::record_shared_memory_usage(
                recorder as *mut ExternalStringRecorder,
                (*this).other_data.get() as *const rt::c_void,
                size_of::<usize>(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceWithSecondaryStorageVtable {
    pub destroy: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub delete: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub is_cacheable: unsafe fn(*const StringResourceWithSecondaryStorage) -> bool,
    pub unaccount: unsafe fn(*mut StringResourceWithSecondaryStorage, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResourceWithSecondaryStorage) -> usize,
    pub estimate_shared_memory_usage:
        unsafe fn(*const StringResourceWithSecondaryStorage, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub lock: unsafe fn(*const StringResourceWithSecondaryStorage),
    pub unlock: unsafe fn(*const StringResourceWithSecondaryStorage),
    pub data: unsafe fn(*const StringResourceWithSecondaryStorage) -> *const i8,
    pub length: unsafe fn(*const StringResourceWithSecondaryStorage) -> usize,
}

pub static STRING_RESOURCE_WITH_SECONDARY_STORAGE_VTABLE: rt::Const<(
    rt::VTable<StringResourceWithSecondaryStorageVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringResourceWithSecondaryStorageVtable {
        destroy: StringResourceWithSecondaryStorage::destroy,
        delete: |p0| unsafe {
            StringResourceWithSecondaryStorage::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: StringResourceWithSecondaryStorage::estimate_memory_usage,
        estimate_shared_memory_usage: StringResourceWithSecondaryStorage::estimate_shared_memory_usage,
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: StringResourceWithSecondaryStorage::data,
        length: StringResourceWithSecondaryStorage::length,
    },
},));

pub unsafe fn test_heap_snapshot_external_string() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    let mut f =
        Local::<Function>::cast(compile_run_str(c"(function (name, value) { globalThis[name] = value; })".as_ptr()));
    let add_global = TestHeapSnapshotExternalStringClosure { f: &raw mut f, env };
    TestHeapSnapshotExternalStringClosure::call(
        &raw const add_global,
        v8_str(PROPERTY_NAME1.p() as *const i8),
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_external_two_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceNotReportingSize>()) as *mut StringResourceNotReportingSize,
                StringResourceNotReportingSize::new(),
            ) as *mut ExternalStringResource,
        ))),
    );
    TestHeapSnapshotExternalStringClosure::call(
        &raw const add_global,
        v8_str(PROPERTY_NAME2.p() as *const i8),
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceReportingSize>()) as *mut StringResourceReportingSize,
                StringResourceReportingSize::new(),
            ) as *mut ExternalOneByteStringResource,
        ))),
    );
    rt::scoped!(
        shared_ptr<basic_string<i8>>,
        shared_content_1 =
            make_shared::<*const [i8; 16], basic_string<i8>, *const [i8; 16]>(rt::literal(b"a shared string\0"))
    );
    rt::scoped!(
        shared_ptr<basic_string<i8>>,
        shared_content_2 =
            make_shared::<*const [i8; 22], basic_string<i8>, *const [i8; 22]>(rt::literal(b"another shared string\0"))
    );
    rt::scoped!(shared_ptr<usize>, shared_number = make_shared_2::<usize>());
    TestHeapSnapshotExternalStringClosure::call(
        &raw const add_global,
        v8_str(PROPERTY_NAME3.p() as *const i8),
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                    as *mut StringResourceWithSecondaryStorage,
                StringResourceWithSecondaryStorage::new(
                    <shared_ptr<basic_string<i8>>>::new_copy(shared_content_1),
                    <shared_ptr<usize>>::new_copy(shared_number),
                ),
            ) as *mut ExternalOneByteStringResource,
        ))),
    );
    TestHeapSnapshotExternalStringClosure::call(
        &raw const add_global,
        v8_str(PROPERTY_NAME4.p() as *const i8),
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                    as *mut StringResourceWithSecondaryStorage,
                StringResourceWithSecondaryStorage::new(
                    <shared_ptr<basic_string<i8>>>::new_copy(shared_content_1),
                    <shared_ptr<usize>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                ),
            ) as *mut ExternalOneByteStringResource,
        ))),
    );
    TestHeapSnapshotExternalStringClosure::call(
        &raw const add_global,
        v8_str(PROPERTY_NAME5.p() as *const i8),
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                    as *mut StringResourceWithSecondaryStorage,
                StringResourceWithSecondaryStorage::new(
                    <shared_ptr<basic_string<i8>>>::new_copy(shared_content_2),
                    <shared_ptr<usize>>::new_copy(shared_number),
                ),
            ) as *mut ExternalOneByteStringResource,
        ))),
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let string_1 =
        get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME1.p() as *const i8);
    check_2!(string_1, c"string_1");
    check_eq_3!(get_size(string_1), size_of::<ExternalTwoByteString>().wrapping_add(2usize.wrapping_mul(34)), c"GetSize(string_1) == sizeof(i::ExternalTwoByteString) + 2 * strlen(StringResourceNotReportingSize::kNarrowString)");
    let string_2 =
        get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME2.p() as *const i8);
    check_2!(string_2, c"string_2");
    check_eq_3!(
        get_size(string_2),
        size_of::<ExternalOneByteString>() + StringResourceReportingSize::MEMORY_USAGE,
        c"GetSize(string_2) == sizeof(i::ExternalOneByteString) + StringResourceReportingSize::kMemoryUsage"
    );
    let string_3 =
        get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME3.p() as *const i8);
    check_2!(string_3, c"string_3");
    check_eq_3!(
        get_size(string_3),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
        c"GetSize(string_3) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_3_data =
        get_property(isolate, string_3, v8_profiler::HeapGraphEdgeType::Internal, c"1 / backing_store".as_ptr());
    check_2!(string_3_data, c"string_3_data");
    check_eq_3!(
        get_size(string_3_data),
        size_of::<basic_string<i8>>().wrapping_add(<basic_string<i8>>::size(shared_content_1.arrow())),
        c"GetSize(string_3_data) == sizeof(std::string) + shared_content_1->size()"
    );
    let string_3_other_data =
        get_property(isolate, string_3, v8_profiler::HeapGraphEdgeType::Internal, c"2 / backing_store".as_ptr());
    check_2!(string_3_other_data, c"string_3_other_data");
    check_eq_3!(get_size(string_3_other_data), size_of::<usize>(), c"GetSize(string_3_other_data) == sizeof(size_t)");
    let string_4 =
        get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME4.p() as *const i8);
    check_2!(string_4, c"string_4");
    check_eq_3!(
        get_size(string_4),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
        c"GetSize(string_4) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_4_data =
        get_property(isolate, string_4, v8_profiler::HeapGraphEdgeType::Internal, c"1 / backing_store".as_ptr());
    let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(string_3_data, string_4_data);
    rt::check!(_cmp, v8_fatal, c"string_3_data == string_4_data");
    let string_4_other_data =
        get_property(isolate, string_4, v8_profiler::HeapGraphEdgeType::Internal, c"2 / backing_store".as_ptr());
    check_null!(string_4_other_data, c"(string_4_other_data) == nullptr");
    let string_5 =
        get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME5.p() as *const i8);
    check_2!(string_5, c"string_5");
    check_eq_3!(
        get_size(string_5),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
        c"GetSize(string_5) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_5_data =
        get_property(isolate, string_5, v8_profiler::HeapGraphEdgeType::Internal, c"1 / backing_store".as_ptr());
    check_2!(string_5_data, c"string_5_data");
    check_eq_3!(
        get_size(string_5_data),
        size_of::<basic_string<i8>>().wrapping_add(<basic_string<i8>>::size(shared_content_2.arrow())),
        c"GetSize(string_5_data) == sizeof(std::string) + shared_content_2->size()"
    );
    let string_5_other_data =
        get_property(isolate, string_5, v8_profiler::HeapGraphEdgeType::Internal, c"2 / backing_store".as_ptr());
    let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(string_3_other_data, string_5_other_data);
    rt::check!(_cmp, v8_fatal, c"string_3_other_data == string_5_other_data");
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_EXTERNAL_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_external_string() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_EXTERNAL_STRING.p(),
        Some(test_heap_snapshot_external_string),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotExternalString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_EXTERNAL_STRING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotExternalStringClosure {
    pub f: *mut Local<Function>,
    pub env: *mut LocalContext,
}

impl TestHeapSnapshotExternalStringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, name: Local<String>, value: Local<Value>) {
        let mut args: [Local<Value>; 2] = [Local::<Value>::from_local(name), value];
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow((*this).f),
            LocalContext::local((*this).env),
            Local::<Value>::from_local_object(Context::global(LocalContext::arrow((*this).env))),
            2,
            &raw mut args as *mut Local<Value>,
        ));
    }
}

pub static PROPERTY_NAME1: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"first external string"));

pub static PROPERTY_NAME2: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"second external string"));

pub static PROPERTY_NAME3: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"third external string"));

pub static PROPERTY_NAME4: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"fourth external string"));

pub static PROPERTY_NAME5: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"fifth external string"));

/// TODO(https://crbug.com/333672197): remove.
pub unsafe fn get_hidden_prototype(isolate: *mut Isolate, global_proxy: Local<Object>) -> Local<Object> {
    let i_isolate = isolate as *mut isolate::Isolate;
    let i_global_proxy = DirectHandle::<JSGlobalProxy>::from_handle(cast::<
        Handle<JSReceiver>,
        Handle<JSGlobalProxy>,
        JSGlobalProxy,
        JSReceiver,
    >(Utils::open_handle_object(
        Local::<Object>::deref(&raw const global_proxy),
    )));
    let global = DirectHandle::<JSObject>::with_object(
        cast::<TaggedJSPrototype, Tagged<JSObject>, JSObject, Union<JSReceiver, Null>>(Map::prototype(
            HeapObject::map(i_global_proxy.arrow().arrow().arrow() as *const HeapObject).arrow(),
        )),
        i_isolate,
    );
    Utils::to_local_js_object(global)
}

pub unsafe fn test_heap_snapshot_cons_string() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const global_template), 1);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            global_template,
            Local::<Value>::new()
        )
    );
    let global_proxy = Context::global(LocalContext::arrow(env));
    check_eq!(
        1,
        Object::internal_field_count(Local::<Object>::arrow(&raw const global_proxy)),
        c"1 == global_proxy->InternalFieldCount()"
    );
    let global = get_hidden_prototype(isolate, global_proxy);
    check_eq!(
        1,
        Object::internal_field_count(Local::<Object>::arrow(&raw const global)),
        c"1 == global->InternalFieldCount()"
    );
    let factory = isolate::Isolate::factory(CcTest::i_isolate());
    let first =
        Factory::new_string_from_static_chars::<11>(factory, rt::literal(b"0123456789\0"), AllocationType::Young);
    let second =
        Factory::new_string_from_static_chars::<11>(factory, rt::literal(b"0123456789\0"), AllocationType::Young);
    let cons_string = DirectHandle::<string::String>::from_handle(
        FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            first,
            second,
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    Object::set_internal_field(
        Local::<Object>::arrow(&raw const global_proxy),
        0,
        Local::<Data>::from_local(to_api_handle::<String>(DirectHandle::<objects::Object>::from_direct_handle(
            cons_string,
        ))),
    );
    Object::set_internal_field(
        Local::<Object>::arrow(&raw const global),
        0,
        Local::<Data>::from_local(to_api_handle::<String>(DirectHandle::<objects::Object>::from_direct_handle(
            cons_string,
        ))),
    );
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global_node = get_global_object(snapshot, true);
    let string_node = get_property(isolate, global_node, v8_profiler::HeapGraphEdgeType::Internal, c"0".as_ptr());
    check_2!(string_node, c"string_node");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::ConsString, HeapGraphNode::get_type(string_node));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kConsString == string_node->GetType()");
    let first_node = get_property(isolate, string_node, v8_profiler::HeapGraphEdgeType::Internal, c"first".as_ptr());
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::String, HeapGraphNode::get_type(first_node));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kString == first_node->GetType()");
    let second_node = get_property(isolate, string_node, v8_profiler::HeapGraphEdgeType::Internal, c"second".as_ptr());
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::String, HeapGraphNode::get_type(second_node));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kString == second_node->GetType()");
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_CONS_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_cons_string() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_CONS_STRING.p(),
        Some(test_heap_snapshot_cons_string),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotConsString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_CONS_STRING.p());
}

pub unsafe fn test_heap_snapshot_symbol() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"a = Symbol('mySymbol');\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a, c"a");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNode::get_type(a), HeapGraphNodeType::Symbol);
    rt::check!(_cmp, v8_fatal, c"a->GetType() == v8::HeapGraphNode::kSymbol");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"symbol".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(a))
        )),
        c"v8_str(\"symbol\")->Equals(env.local(), a->GetName()).FromJust()"
    );
    let name = get_property(LocalContext::isolate(env), a, v8_profiler::HeapGraphEdgeType::Internal, c"name".as_ptr());
    check_2!(name, c"name");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"mySymbol".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(name))
        )),
        c"v8_str(\"mySymbol\")->Equals(env.local(), name->GetName()).FromJust()"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SYMBOL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_symbol() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_SYMBOL.p(),
        Some(test_heap_snapshot_symbol),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotSymbol".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SYMBOL.p());
}

pub unsafe fn test_heap_snapshot_weak_collection() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"k = {}; v = {}; s = 'str';\nws = new WeakSet(); ws.add(k); ws.add(v); ws[s] = s;\nwm = new WeakMap(); wm.set(k, v); wm[s] = s;\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let k = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"k".as_ptr());
    check_2!(k, c"k");
    let v = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"v".as_ptr());
    check_2!(v, c"v");
    let s = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"s".as_ptr());
    check_2!(s, c"s");
    let ws = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"ws".as_ptr());
    check_2!(ws, c"ws");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(ws));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == ws->GetType()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"WeakSet".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(ws))
        )),
        c"v8_str(\"WeakSet\")->Equals(env.local(), ws->GetName()).FromJust()"
    );
    let ws_table =
        get_property(LocalContext::isolate(env), ws, v8_profiler::HeapGraphEdgeType::Internal, c"table".as_ptr());
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Array, HeapGraphNode::get_type(ws_table));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == ws_table->GetType()");
    check_eq!(3, HeapGraphNode::get_children_count(ws_table), c"3 == ws_table->GetChildrenCount()");
    // Verify that WeakSet table has NO edges to k and v.
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(ws_table);
    while i < count {
        let prop = HeapGraphNode::get_child(ws_table, i);
        check_ne_4!(
            HeapGraphNode::get_id(k),
            HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop)),
            c"k->GetId() != prop->GetToNode()->GetId()"
        );
        i += 1;
    }
    let edge_k = find_ephemeron_edge(LocalContext::isolate(env), ws_table, k);
    let edge_v = find_ephemeron_edge(LocalContext::isolate(env), ws_table, v);
    check_not_null!(edge_k, c"(edge_k) != nullptr");
    check_not_null!(edge_v, c"(edge_v) != nullptr");
    check_eq_2!(
        HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(edge_k)),
        HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(edge_v)),
        c"edge_k->GetToNode()->GetId() == edge_v->GetToNode()->GetId()"
    );
    let ws_s = get_property(LocalContext::isolate(env), ws, v8_profiler::HeapGraphEdgeType::Property, c"str".as_ptr());
    check_2!(ws_s, c"ws_s");
    check_eq_2!(HeapGraphNode::get_id(s), HeapGraphNode::get_id(ws_s), c"s->GetId() == ws_s->GetId()");
    let wm = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"wm".as_ptr());
    check_2!(wm, c"wm");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(wm));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == wm->GetType()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"WeakMap".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(wm))
        )),
        c"v8_str(\"WeakMap\")->Equals(env.local(), wm->GetName()).FromJust()"
    );
    let wm_table =
        get_property(LocalContext::isolate(env), wm, v8_profiler::HeapGraphEdgeType::Internal, c"table".as_ptr());
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Array, HeapGraphNode::get_type(wm_table));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == wm_table->GetType()");
    check_gt!(HeapGraphNode::get_children_count(wm_table), 0, c"wm_table->GetChildrenCount() > 0");
    let mut wm_ephemeron_edges_to_v: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(wm_table);
    while i < count {
        let prop = HeapGraphNode::get_child(wm_table, i);
        // Verify NO edge to k.
        check_ne_4!(
            HeapGraphNode::get_id(k),
            HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop)),
            c"k->GetId() != prop->GetToNode()->GetId()"
        );
        if HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop)) == HeapGraphNode::get_id(v) {
            let _cmp = cmp_eq_impl_heap_graph_edge_type(
                v8_profiler::HeapGraphEdgeType::Internal,
                v8_profiler::HeapGraphEdge::get_type(prop),
            );
            rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == prop->GetType()");
            rt::object!(
                prop_name =
                    Utf8Value::construct(LocalContext::isolate(env), v8_profiler::HeapGraphEdge::get_name(prop))
            );
            check_not_null!(
                strstr(Utf8Value::deref(prop_name), c"pair in WeakMap".as_ptr()),
                c"(strstr(*prop_name, \"pair in WeakMap\")) != nullptr"
            );
            wm_ephemeron_edges_to_v = wm_ephemeron_edges_to_v.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(1, wm_ephemeron_edges_to_v, c"1 == wm_ephemeron_edges_to_v");
    // Verify that k has an ephemeron edge to v.
    let mut k_ephemeron_edges_to_v: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(k);
    while i < count {
        let prop = HeapGraphNode::get_child(k, i);
        if HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop)) == HeapGraphNode::get_id(v) {
            let _cmp = cmp_eq_impl_heap_graph_edge_type(
                v8_profiler::HeapGraphEdgeType::Internal,
                v8_profiler::HeapGraphEdge::get_type(prop),
            );
            rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == prop->GetType()");
            rt::object!(
                prop_name =
                    Utf8Value::construct(LocalContext::isolate(env), v8_profiler::HeapGraphEdge::get_name(prop))
            );
            check_not_null!(
                strstr(Utf8Value::deref(prop_name), c"pair in WeakMap".as_ptr()),
                c"(strstr(*prop_name, \"pair in WeakMap\")) != nullptr"
            );
            k_ephemeron_edges_to_v = k_ephemeron_edges_to_v.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(1, k_ephemeron_edges_to_v, c"1 == k_ephemeron_edges_to_v");
    let wm_s = get_property(LocalContext::isolate(env), wm, v8_profiler::HeapGraphEdgeType::Property, c"str".as_ptr());
    check_2!(wm_s, c"wm_s");
    check_eq_2!(HeapGraphNode::get_id(s), HeapGraphNode::get_id(wm_s), c"s->GetId() == wm_s->GetId()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_WEAK_COLLECTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_weak_collection() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_WEAK_COLLECTION.p(),
        Some(test_heap_snapshot_weak_collection),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotWeakCollection".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_WEAK_COLLECTION.p());
}

pub unsafe fn test_heap_snapshot_collection() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"k = {}; v = {}; s = 'str';\nset = new Set(); set.add(k); set.add(v); set[s] = s;\nmap = new Map(); map.set(k, v); map[s] = s;\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let k = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"k".as_ptr());
    check_2!(k, c"k");
    let v = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"v".as_ptr());
    check_2!(v, c"v");
    let s = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"s".as_ptr());
    check_2!(s, c"s");
    let set =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"set".as_ptr());
    check_2!(set, c"set");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(set));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == set->GetType()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"Set".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(set))
        )),
        c"v8_str(\"Set\")->Equals(env.local(), set->GetName()).FromJust()"
    );
    let set_table =
        get_property(LocalContext::isolate(env), set, v8_profiler::HeapGraphEdgeType::Internal, c"table".as_ptr());
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Array, HeapGraphNode::get_type(set_table));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == set_table->GetType()");
    check_gt!(HeapGraphNode::get_children_count(set_table), 0, c"set_table->GetChildrenCount() > 0");
    let mut entries: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(set_table);
    while i < count {
        let prop = HeapGraphNode::get_child(set_table, i);
        let to_node_id = HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop));
        if to_node_id == HeapGraphNode::get_id(k) || to_node_id == HeapGraphNode::get_id(v) {
            entries = entries.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(2, entries, c"2 == entries");
    let set_s =
        get_property(LocalContext::isolate(env), set, v8_profiler::HeapGraphEdgeType::Property, c"str".as_ptr());
    check_2!(set_s, c"set_s");
    check_eq_2!(HeapGraphNode::get_id(s), HeapGraphNode::get_id(set_s), c"s->GetId() == set_s->GetId()");
    let map =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"map".as_ptr());
    check_2!(map, c"map");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(map));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == map->GetType()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"Map".as_ptr())) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(map))
        )),
        c"v8_str(\"Map\")->Equals(env.local(), map->GetName()).FromJust()"
    );
    let map_table =
        get_property(LocalContext::isolate(env), map, v8_profiler::HeapGraphEdgeType::Internal, c"table".as_ptr());
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Array, HeapGraphNode::get_type(map_table));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == map_table->GetType()");
    check_gt!(HeapGraphNode::get_children_count(map_table), 0, c"map_table->GetChildrenCount() > 0");
    entries = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(map_table);
    while i < count {
        let prop = HeapGraphNode::get_child(map_table, i);
        let to_node_id = HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop));
        if to_node_id == HeapGraphNode::get_id(k) || to_node_id == HeapGraphNode::get_id(v) {
            entries = entries.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(2, entries, c"2 == entries");
    let map_s =
        get_property(LocalContext::isolate(env), map, v8_profiler::HeapGraphEdgeType::Property, c"str".as_ptr());
    check_2!(map_s, c"map_s");
    check_eq_2!(HeapGraphNode::get_id(s), HeapGraphNode::get_id(map_s), c"s->GetId() == map_s->GetId()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_COLLECTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_collection() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_COLLECTION.p(),
        Some(test_heap_snapshot_collection),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotCollection".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_COLLECTION.p());
}

pub static DEFERRED_MODULE_DEPENDENCY: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_deferred_module_dependency() {
    rt::at_exit!(DEFERRED_MODULE_DEPENDENCY.p());
}

pub unsafe fn deferred_module_resolve_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    MaybeLocal::from_local(PersistentBase::<Module>::get(
        DEFERRED_MODULE_DEPENDENCY.p() as *const PersistentBase<Module>,
        CcTest::isolate(),
    ))
}

pub unsafe fn deferred_module_resolve_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    deferred_module_resolve_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn compile_module_for_snapshot(isolate: *mut Isolate, name: *const i8, source: *const i8) -> Local<Module> {
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::<Value>::from_local(v8_str(name)),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new()
        )
    );
    rt::scoped!(
        ScriptCompilerSource,
        compiler_source = ScriptCompilerSource::with_origin(
            v8_str(source),
            origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
        isolate,
        &raw mut compiler_source,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
}

/// Evaluates a module whose imports all resolve to deferred_module_dependency.
pub unsafe fn evaluate_module_for_snapshot(context: Local<Context>, name: *const i8, source: *const i8) {
    let module = compile_module_for_snapshot(CcTest::isolate(), name, source);
    check!(
        Maybe::<bool>::to_checked(&Module::instantiate_module_2(
            Local::<Module>::arrow(&raw const module),
            context,
            Some(deferred_module_resolve_callback_plain),
            None
        )),
        c"module->InstantiateModule(context, DeferredModuleResolveCallback) .ToChecked()"
    );
    MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(Local::<Module>::arrow(&raw const module), context));
}

/// Returns whether |to| can be reached from |from| by following at most |depth|
/// edges.
pub unsafe fn is_reachable(from: *const HeapGraphNode, to: *const HeapGraphNode, depth: i32) -> bool {
    if HeapGraphNode::get_id(from) == HeapGraphNode::get_id(to) {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(from);
    while i < count {
        if is_reachable(
            v8_profiler::HeapGraphEdge::get_to_node(HeapGraphNode::get_child(from, i)),
            to,
            depth.wrapping_sub(1),
        ) {
            return true;
        }
        i += 1;
    }
    false
}

/// A deferred module namespace must reference its module in heap snapshots,
/// and the module must reference both its namespaces and, once evaluated, its
/// exports. Taking a snapshot must not evaluate the deferred module.
pub unsafe fn test_heap_snapshot_deferred_module_namespace() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_defer_import_eval, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    PersistentBase::<Module>::reset_with_isolate(
        DEFERRED_MODULE_DEPENDENCY.p() as *mut PersistentBase<Module>,
        isolate,
        &compile_module_for_snapshot(
            isolate,
            c"dependency".as_ptr(),
            c"globalThis.evaluated = true;\nexport const foo = {};\nglobalThis.foo = foo;".as_ptr(),
        ),
    );
    evaluate_module_for_snapshot(
        context,
        c"deferred-importer".as_ptr(),
        c"import defer * as ns from 'dependency';\nglobalThis.ns = ns;".as_ptr(),
    );
    let mut snapshot: *const HeapSnapshot = {
        // Evaluating the deferred module while taking the snapshot would be fatal.
        rt::object!(no_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::CRASH_ON_FAILURE));
        HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new())
    };
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check!(
        Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            context,
            Local::<Value>::from_local(v8_str(c"evaluated".as_ptr()))
        )))),
        c"env->Global() ->Get(context, v8_str(\"evaluated\")) .ToLocalChecked() ->IsUndefined()"
    );
    let mut global = get_global_object(snapshot, true);
    let mut ns = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"ns".as_ptr());
    check_not_null!(ns, c"(ns) != nullptr");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(ns));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == ns->GetType()");
    let _cmp = cmp_eq_impl_string_view(
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Deferred Module".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8>::from_s(get_name(ns)),
    );
    rt::check!(_cmp, v8_fatal, c"std::string_view{\"Deferred Module\"} == std::string_view{GetName(ns)}");
    let mut module = get_child_by_name(ns, c"system / SourceTextModule".as_ptr());
    check_not_null!(module, c"(module) != nullptr");
    // The module holds the namespace through a Cell.
    check!(is_reachable(module, ns, 2), c"IsReachable(module, ns, 2)");
    // Evaluate the module, and import it eagerly as well.
    compile_run_str(c"ns.foo".as_ptr());
    evaluate_module_for_snapshot(
        context,
        c"eager-importer".as_ptr(),
        c"import * as eager from 'dependency';\nglobalThis.eager = eager;".as_ptr(),
    );
    check!(
        Value::is_true(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            context,
            Local::<Value>::from_local(v8_str(c"evaluated".as_ptr()))
        )))),
        c"env->Global() ->Get(context, v8_str(\"evaluated\")) .ToLocalChecked() ->IsTrue()"
    );
    snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    global = get_global_object(snapshot, true);
    ns = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"ns".as_ptr());
    check_not_null!(ns, c"(ns) != nullptr");
    let _cmp = cmp_eq_impl_string_view(
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Deferred Module".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8>::from_s(get_name(ns)),
    );
    rt::check!(_cmp, v8_fatal, c"std::string_view{\"Deferred Module\"} == std::string_view{GetName(ns)}");
    let eager = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"eager".as_ptr());
    check_not_null!(eager, c"(eager) != nullptr");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Object, HeapGraphNode::get_type(eager));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == eager->GetType()");
    let _cmp = cmp_eq_impl_string_view(
        basic_string_view::<i8, CharTraitsI8> { __data: c"Module".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8>::from_s(get_name(eager)),
    );
    rt::check!(_cmp, v8_fatal, c"std::string_view{\"Module\"} == std::string_view{GetName(eager)}");
    check_ne_4!(HeapGraphNode::get_id(ns), HeapGraphNode::get_id(eager), c"ns->GetId() != eager->GetId()");
    // Both namespaces reference the same module, which references both of them.
    module = get_child_by_name(ns, c"system / SourceTextModule".as_ptr());
    check_not_null!(module, c"(module) != nullptr");
    let eager_module = get_child_by_name(eager, c"system / SourceTextModule".as_ptr());
    check_not_null!(eager_module, c"(eager_module) != nullptr");
    check_eq_2!(
        HeapGraphNode::get_id(module),
        HeapGraphNode::get_id(eager_module),
        c"module->GetId() == eager_module->GetId()"
    );
    check!(is_reachable(module, ns, 2), c"IsReachable(module, ns, 2)");
    check!(is_reachable(module, eager, 2), c"IsReachable(module, eager, 2)");
    // The module references the value of its export through the export's Cell.
    let foo = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"foo".as_ptr());
    check_not_null!(foo, c"(foo) != nullptr");
    check!(is_reachable(module, foo, 3), c"IsReachable(module, foo, 3)");
    PersistentBase::<Module>::reset(DEFERRED_MODULE_DEPENDENCY.p() as *mut PersistentBase<Module>);
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_DEFERRED_MODULE_NAMESPACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_deferred_module_namespace() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_DEFERRED_MODULE_NAMESPACE.p(),
        Some(test_heap_snapshot_deferred_module_namespace),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotDeferredModuleNamespace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_DEFERRED_MODULE_NAMESPACE.p());
}

pub unsafe fn test_heap_snapshot_map() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function Z() { this.foo = {}; this.bar = 0; }\nz = new Z();\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let z = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"z".as_ptr());
    check_2!(z, c"z");
    let map = get_property(LocalContext::isolate(env), z, v8_profiler::HeapGraphEdgeType::Internal, c"map".as_ptr());
    check_2!(map, c"map");
    check_2!(
        get_property(LocalContext::isolate(env), map, v8_profiler::HeapGraphEdgeType::Internal, c"map".as_ptr()),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"map\")"
    );
    check_2!(
        get_property(LocalContext::isolate(env), map, v8_profiler::HeapGraphEdgeType::Internal, c"prototype".as_ptr()),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"prototype\")"
    );
    let parent_map = get_property(
        LocalContext::isolate(env),
        map,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"back_pointer".as_ptr(),
    );
    check_2!(parent_map, c"parent_map");
    check_2!(
        get_property(
            LocalContext::isolate(env),
            map,
            v8_profiler::HeapGraphEdgeType::Internal,
            c"back_pointer".as_ptr()
        ),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"back_pointer\")"
    );
    check_2!(
        get_property(
            LocalContext::isolate(env),
            map,
            v8_profiler::HeapGraphEdgeType::Internal,
            c"descriptors".as_ptr()
        ),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"descriptors\")"
    );
    check_2!(
        get_property(
            LocalContext::isolate(env),
            parent_map,
            v8_profiler::HeapGraphEdgeType::Weak,
            c"transition".as_ptr()
        ),
        c"GetProperty(env.isolate(), parent_map, v8::HeapGraphEdge::kWeak, \"transition\")"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_map() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_MAP.p(),
        Some(test_heap_snapshot_map),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_MAP.p());
}

pub unsafe fn test_heap_snapshot_internal_references() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const global_template), 2);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            global_template,
            Local::<Value>::new()
        )
    );
    let global_proxy = Context::global(LocalContext::arrow(env));
    let global = get_hidden_prototype(isolate, global_proxy);
    check_eq!(
        2,
        Object::internal_field_count(Local::<Object>::arrow(&raw const global)),
        c"2 == global->InternalFieldCount()"
    );
    let obj = Object::make(isolate);
    Object::set_internal_field(
        Local::<Object>::arrow(&raw const global),
        0,
        Local::<Data>::from_local_number(v8_num(17.0)),
    );
    Object::set_internal_field(Local::<Object>::arrow(&raw const global), 1, Local::<Data>::from_local_object(obj));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global_node = get_global_object(snapshot, true);
    // The first reference will not present, because it's a Smi.
    check!(
        get_property(LocalContext::isolate(env), global_node, v8_profiler::HeapGraphEdgeType::Internal, c"0".as_ptr())
            .is_null(),
        c"!GetProperty(env.isolate(), global_node, v8::HeapGraphEdge::kInternal, \"0\")"
    );
    // The second reference is to an object.
    check_2!(
        get_property(LocalContext::isolate(env), global_node, v8_profiler::HeapGraphEdgeType::Internal, c"1".as_ptr()),
        c"GetProperty(env.isolate(), global_node, v8::HeapGraphEdge::kInternal, \"1\")"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_INTERNAL_REFERENCES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_internal_references() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_INTERNAL_REFERENCES.p(),
        Some(test_heap_snapshot_internal_references),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotInternalReferences".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_INTERNAL_REFERENCES.p());
}

pub unsafe fn test_heap_snapshot_ephemeron() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"class KeyClass{};\nclass ValueClass{};\nvar wm = new WeakMap();\nfunction foo(key) { wm.set(key, new ValueClass()); }\nvar key = new KeyClass();\nfoo(key);".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let key =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"key".as_ptr());
    check_2!(key, c"key");
    let weakmap =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"wm".as_ptr());
    check_2!(weakmap, c"weakmap");
    let weakmap_table =
        get_property(LocalContext::isolate(env), weakmap, v8_profiler::HeapGraphEdgeType::Internal, c"table".as_ptr());
    {
        rt::check!(!weakmap_table.is_null(), v8_fatal, c"weakmap_table");
    }
    let mut success = false;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(key);
    while i < count {
        let edge = HeapGraphNode::get_child(key, i);
        let child = v8_profiler::HeapGraphEdge::get_to_node(edge);
        if strcmp(c"ValueClass".as_ptr(), get_name(child)) == 0 {
            rt::object!(
                edge_name = Utf8Value::construct(CcTest::isolate(), v8_profiler::HeapGraphEdge::get_name(edge))
            );
            rt::object!(end_of_label = basic_stringstream::construct());
            print_str(
                basic_ostream::shl_u32(
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        (end_of_label as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"/ part of key (KeyClass @".as_ptr(),
                                    ),
                                    HeapGraphNode::get_id(key),
                                ),
                                c") -> value (ValueClass @".as_ptr(),
                            ),
                            HeapGraphNode::get_id(child),
                        ),
                        c") pair in WeakMap (table @".as_ptr(),
                    ),
                    HeapGraphNode::get_id(weakmap_table),
                ),
                c")".as_ptr(),
            );
            rt::check!(
                !{
                    rt::temp!(t, basic_string<i8>);
                    !ends_with(
                        Utf8Value::deref(edge_name),
                        <basic_string<i8>>::c_str({
                            basic_stringstream::str(t.p(), end_of_label);
                            t.live()
                        }),
                    )
                },
                v8_fatal,
                c"EndsWith(*edge_name, end_of_label.str().c_str())"
            );
            success = true;
            break;
        }
        i += 1;
    }
    check!(success, c"success");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_EPHEMERON: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_ephemeron() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_EPHEMERON.p(),
        Some(test_heap_snapshot_ephemeron),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotEphemeron".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_EPHEMERON.p());
}

pub unsafe fn test_heap_snapshot_address_reuse() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function A() {}\nvar a = [];\nfor (var i = 0; i < 10000; ++i)\n  a[i] = new A();\n".as_ptr());
    let snapshot1 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot1, 3), c"ValidateSnapshot(snapshot1)");
    let max_id1 = HeapSnapshot::get_max_snapshot_js_object_id(snapshot1);
    compile_run_str(c"for (var i = 0; i < 10000; ++i)\n  a[i] = new A();\n".as_ptr());
    invoke_major_gc(CcTest::heap());
    let snapshot2 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot2, 3), c"ValidateSnapshot(snapshot2)");
    let global2 = get_global_object(snapshot2, true);
    let array_node =
        get_property(LocalContext::isolate(env), global2, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(array_node, c"array_node");
    let mut wrong_count: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(array_node);
    while i < count {
        'next: {
            let prop = HeapGraphNode::get_child(array_node, i);
            if !matches!(v8_profiler::HeapGraphEdge::get_type(prop), v8_profiler::HeapGraphEdgeType::Element) {
                break 'next;
            }
            let id = HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop));
            if id < max_id1 {
                wrong_count = wrong_count.wrapping_add(1);
            }
        }
        i += 1;
    }
    check_eq!(0, wrong_count, c"0 == wrong_count");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_ADDRESS_REUSE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_address_reuse() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_ADDRESS_REUSE.p(),
        Some(test_heap_snapshot_address_reuse),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotAddressReuse".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_ADDRESS_REUSE.p());
}

pub unsafe fn test_heap_entry_ids_and_array_shift() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function AnObject() {\n    this.first = 'first';\n    this.second = 'second';\n}\nvar a = new Array();\nfor (var i = 0; i < 10; ++i)\n  a.push(new AnObject());\n".as_ptr());
    let snapshot1 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot1, 3), c"ValidateSnapshot(snapshot1)");
    compile_run_str(c"for (var i = 0; i < 1; ++i)\n  a.shift();\n".as_ptr());
    invoke_major_gc(CcTest::heap());
    let snapshot2 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot2, 3), c"ValidateSnapshot(snapshot2)");
    let global1 = get_global_object(snapshot1, true);
    let global2 = get_global_object(snapshot2, true);
    check_ne_4!(0, HeapGraphNode::get_id(global1), c"0u != global1->GetId()");
    check_eq_2!(
        HeapGraphNode::get_id(global1),
        HeapGraphNode::get_id(global2),
        c"global1->GetId() == global2->GetId()"
    );
    let a1 = get_property(LocalContext::isolate(env), global1, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a1, c"a1");
    let _1 =
        get_property(LocalContext::isolate(env), a1, v8_profiler::HeapGraphEdgeType::Internal, c"elements".as_ptr());
    check_2!(_1, c"k1");
    let a2 = get_property(LocalContext::isolate(env), global2, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a2, c"a2");
    let _2 =
        get_property(LocalContext::isolate(env), a2, v8_profiler::HeapGraphEdgeType::Internal, c"elements".as_ptr());
    check_2!(_2, c"k2");
    check_eq_2!(HeapGraphNode::get_id(a1), HeapGraphNode::get_id(a2), c"a1->GetId() == a2->GetId()");
    check_eq_2!(HeapGraphNode::get_id(_1), HeapGraphNode::get_id(_2), c"k1->GetId() == k2->GetId()");
}

pub static REGISTER_TEST_HEAP_ENTRY_IDS_AND_ARRAY_SHIFT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_entry_ids_and_array_shift() {
    CcTest::construct(
        REGISTER_TEST_HEAP_ENTRY_IDS_AND_ARRAY_SHIFT.p(),
        Some(test_heap_entry_ids_and_array_shift),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapEntryIdsAndArrayShift".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_ENTRY_IDS_AND_ARRAY_SHIFT.p());
}

pub unsafe fn test_heap_entry_ids_and_gc() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function A() {}\nfunction B(x) { this.x = x; }\nvar a = new A();\nvar b = new B(a);".as_ptr());
    let snapshot1 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot1, 3), c"ValidateSnapshot(snapshot1)");
    invoke_major_gc(CcTest::heap());
    let snapshot2 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot2, 3), c"ValidateSnapshot(snapshot2)");
    let _cmp = cmp_gt_impl_lhs_u32(HeapSnapshot::get_max_snapshot_js_object_id(snapshot1), 7000);
    rt::check!(_cmp, v8_fatal, c"snapshot1->GetMaxSnapshotJSObjectId() > 7000u");
    check!(
        HeapSnapshot::get_max_snapshot_js_object_id(snapshot1)
            <= HeapSnapshot::get_max_snapshot_js_object_id(snapshot2),
        c"snapshot1->GetMaxSnapshotJSObjectId() <= snapshot2->GetMaxSnapshotJSObjectId()"
    );
    let global1 = get_global_object(snapshot1, true);
    let global2 = get_global_object(snapshot2, true);
    check_ne_4!(0, HeapGraphNode::get_id(global1), c"0u != global1->GetId()");
    check_eq_2!(
        HeapGraphNode::get_id(global1),
        HeapGraphNode::get_id(global2),
        c"global1->GetId() == global2->GetId()"
    );
    let a1 = get_property(LocalContext::isolate(env), global1, v8_profiler::HeapGraphEdgeType::Property, c"A".as_ptr());
    check_2!(a1, c"A1");
    let a2 = get_property(LocalContext::isolate(env), global2, v8_profiler::HeapGraphEdgeType::Property, c"A".as_ptr());
    check_2!(a2, c"A2");
    check_ne_4!(0, HeapGraphNode::get_id(a1), c"0u != A1->GetId()");
    check_eq_2!(HeapGraphNode::get_id(a1), HeapGraphNode::get_id(a2), c"A1->GetId() == A2->GetId()");
    let b1 = get_property(LocalContext::isolate(env), global1, v8_profiler::HeapGraphEdgeType::Property, c"B".as_ptr());
    check_2!(b1, c"B1");
    let b2 = get_property(LocalContext::isolate(env), global2, v8_profiler::HeapGraphEdgeType::Property, c"B".as_ptr());
    check_2!(b2, c"B2");
    check_ne_4!(0, HeapGraphNode::get_id(b1), c"0u != B1->GetId()");
    check_eq_2!(HeapGraphNode::get_id(b1), HeapGraphNode::get_id(b2), c"B1->GetId() == B2->GetId()");
    let a1_2 =
        get_property(LocalContext::isolate(env), global1, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a1_2, c"a1");
    let a2_2 =
        get_property(LocalContext::isolate(env), global2, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check_2!(a2_2, c"a2");
    check_ne_4!(0, HeapGraphNode::get_id(a1_2), c"0u != a1->GetId()");
    check_eq_2!(HeapGraphNode::get_id(a1_2), HeapGraphNode::get_id(a2_2), c"a1->GetId() == a2->GetId()");
    let b1_2 =
        get_property(LocalContext::isolate(env), global1, v8_profiler::HeapGraphEdgeType::Property, c"b".as_ptr());
    check_2!(b1_2, c"b1");
    let b2_2 =
        get_property(LocalContext::isolate(env), global2, v8_profiler::HeapGraphEdgeType::Property, c"b".as_ptr());
    check_2!(b2_2, c"b2");
    check_ne_4!(0, HeapGraphNode::get_id(b1_2), c"0u != b1->GetId()");
    check_eq_2!(HeapGraphNode::get_id(b1_2), HeapGraphNode::get_id(b2_2), c"b1->GetId() == b2->GetId()");
}

pub static REGISTER_TEST_HEAP_ENTRY_IDS_AND_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_entry_ids_and_gc() {
    CcTest::construct(
        REGISTER_TEST_HEAP_ENTRY_IDS_AND_GC.p(),
        Some(test_heap_entry_ids_and_gc),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapEntryIdsAndGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_ENTRY_IDS_AND_GC.p());
}

pub unsafe fn test_heap_snapshot_json_serialization() {
    let isolate = CcTest::isolate();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    compile_run_str(c"function A(s) { this.s = s; }\nfunction B(x) { this.x = x; }\nvar a = new A(\"String \\n\\r\\u0008\\u0081\\u0101\\u0801\\u8001\");\nvar b = new B(a);".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    rt::scoped!(TestJSONStream, stream = TestJSONStream::new());
    HeapSnapshot::serialize(snapshot, &raw mut stream as *mut OutputStream, HeapSnapshotSerializationFormat::JSON);
    check_gt!(TestJSONStream::size(&raw mut stream), 0, c"stream.size() > 0");
    check_eq!(1, TestJSONStream::eos_signaled(&raw mut stream), c"1 == stream.eos_signaled()");
    let mut json = rt::room!(UniqueArray<i8>);
    <UniqueArray<i8>>::new_for_overwrite(&raw mut json, TestJSONStream::size(&raw mut stream) as usize);
    let _json = rt::guard(&raw mut json);
    TestJSONStream::write_to(&raw mut stream, Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(&raw const json)));
    // Verify that snapshot string is valid JSON.
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
        OneByteResource::new(Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(&raw const json))),
    );
    let json_string = MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
        LocalContext::isolate(env),
        json_res as *mut ExternalOneByteStringResource,
    ));
    let context = Context::make(
        LocalContext::isolate(env),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let snapshot_parse_result = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
        context,
        json_string,
        optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
    ));
    check!(
        Value::is_object(Local::<Value>::arrow(&raw const snapshot_parse_result)),
        c"snapshot_parse_result->IsObject()"
    );
    // Verify that snapshot object has required fields.
    let parsed_snapshot = snapshot_parse_result.as_();
    check!(
        Value::is_object(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"snapshot".as_ptr()))
        )))),
        c"parsed_snapshot->Get(env.local(), v8_str(\"snapshot\")) .ToLocalChecked() ->IsObject()"
    );
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"nodes".as_ptr()))
        )))),
        c"parsed_snapshot->Get(env.local(), v8_str(\"nodes\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"edges".as_ptr()))
        )))),
        c"parsed_snapshot->Get(env.local(), v8_str(\"edges\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"locations".as_ptr()))
        )))),
        c"parsed_snapshot->Get(env.local(), v8_str(\"locations\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"strings".as_ptr()))
        )))),
        c"parsed_snapshot->Get(env.local(), v8_str(\"strings\")) .ToLocalChecked() ->IsArray()"
    );
    // Get node and edge "member" offsets.
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"parsed".as_ptr())),
        Local::<Value>::from_local_object(parsed_snapshot),
    ));
    let meta_analysis_result = compile_run_str(c"var meta = parsed.snapshot.meta;\nvar edge_count_offset = meta.node_fields.indexOf('edge_count');\nvar node_fields_count = meta.node_fields.length;\nvar edge_fields_count = meta.edge_fields.length;\nvar edge_type_offset = meta.edge_fields.indexOf('type');\nvar edge_name_offset = meta.edge_fields.indexOf('name_or_index');\nvar edge_to_node_offset = meta.edge_fields.indexOf('to_node');\nvar property_type =    meta.edge_types[edge_type_offset].indexOf('property');\nvar shortcut_type =    meta.edge_types[edge_type_offset].indexOf('shortcut');\nvar internal_type =    meta.edge_types[edge_type_offset].indexOf('internal');\nvar node_count = parsed.nodes.length / node_fields_count;\nvar first_edge_indexes = parsed.first_edge_indexes = [];\nfor (var i = 0, first_edge_index = 0; i < node_count; ++i) {\n  first_edge_indexes[i] = first_edge_index;\n  first_edge_index += edge_fields_count *\n      parsed.nodes[i * node_fields_count + edge_count_offset];\n}\nfirst_edge_indexes[node_count] = first_edge_index;\n".as_ptr());
    check!(!meta_analysis_result.base.base.is_empty(), c"!meta_analysis_result.IsEmpty()");
    // A helper function for processing encoded nodes.
    compile_run_str(c"function GetChildPosByProperty(pos, prop_name, prop_type) {\n  if (typeof(pos) != 'number') {\n    throw new Error('Pos must be a number: ' + pos);\n  }\n  var nodes = parsed.nodes;\n  var edges = parsed.edges;\n  var strings = parsed.strings;\n  var node_ordinal = pos / node_fields_count;\n  for (var i = parsed.first_edge_indexes[node_ordinal],\n      count = parsed.first_edge_indexes[node_ordinal + 1];\n      i < count; i += edge_fields_count) {\n    if (edges[i + edge_type_offset] === prop_type\n        && strings[edges[i + edge_name_offset]] === prop_name)\n      return edges[i + edge_to_node_offset];\n  }\n  var prop_type_name = meta.edge_types[edge_type_offset][prop_type];\n  throw new Error('Child property \"' + prop_name + '\" with type \"' +                  prop_type_name + '\" not found');\n}\n".as_ptr());
    // Get the string index using the path:
    //   <root> -> <native_context>.<global_object>.b.x.s
    let string_obj_pos_val = compile_run_str(c"var name_offset = meta.node_fields.indexOf('name');\nvar native_context_pos = -1;\nfor (var i = 0; i < parsed.nodes.length; i += node_fields_count) {\n  var name = parsed.strings[parsed.nodes[i + name_offset]];\n  if (name && name.indexOf('system / NativeContext') === 0) {\n    native_context_pos = i;\n    break;\n  }\n}\nGetChildPosByProperty(\n  GetChildPosByProperty(\n    GetChildPosByProperty(      GetChildPosByProperty(        native_context_pos,        \"global_object\", internal_type),\n      \"b\", property_type),\n    \"x\", property_type),  \"s\", property_type)".as_ptr());
    check!(!string_obj_pos_val.base.base.is_empty(), c"!string_obj_pos_val.IsEmpty()");
    let string_obj_pos: i32 =
        rt::f64_to_i32(Number::value(Local::<Number>::arrow(&MaybeLocal::<Number>::to_local_checked(
            &mut Value::to_number(Local::<Value>::arrow(&raw const string_obj_pos_val), LocalContext::local(env)),
        ))));
    let nodes_array = MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"nodes".as_ptr())),
        ))),
        LocalContext::local(env),
    ));
    let string_index: i32 = rt::f64_to_i32(Number::value(Local::<Number>::arrow(
        &MaybeLocal::<Number>::to_local_checked(&mut Value::to_number(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                Local::<Object>::arrow(&raw const nodes_array),
                LocalContext::local(env),
                string_obj_pos.wrapping_add(1) as u32,
            ))),
            LocalContext::local(env),
        )),
    )));
    check_gt!(string_index, 0, c"string_index > 0");
    let strings_array = MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const parsed_snapshot),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"strings".as_ptr())),
        ))),
        LocalContext::local(env),
    ));
    let string = MaybeLocal::<String>::to_local_checked(&mut Value::to_string(
        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Object>::arrow(&raw const strings_array),
            LocalContext::local(env),
            string_index as u32,
        ))),
        LocalContext::local(env),
    ));
    let ref_string = MaybeLocal::<String>::to_local_checked(&mut Value::to_string(
        Local::<Value>::arrow(&compile_run_str(c"\"String \\n\\r\\u0008\\u0081\\u0101\\u0801\\u8001\"".as_ptr())),
        LocalContext::local(env),
    ));
    let _cmp: bool = {
        rt::temp!(t, Utf8Value);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, Utf8Value);
        rt::temp!(t_4, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t_2.p(),
            Utf8Value::deref({
                Utf8Value::construct(t.p(), LocalContext::isolate(env), Local::<Value>::from_local(ref_string));
                t.live()
            }),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t_2.live(), {
            <basic_string<i8>>::construct_with_s(
                t_4.p(),
                Utf8Value::deref({
                    Utf8Value::construct(t_3.p(), LocalContext::isolate(env), Local::<Value>::from_local(string));
                    t_3.live()
                }),
                rt::zeroed!(allocator<i8>),
            );
            t_4.live()
        })
    };
    rt::check!(_cmp, v8_fatal, c"std::string(*v8::String::Utf8Value(env.isolate(), ref_string)) == std::string(*v8::String::Utf8Value(env.isolate(), string))");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_json_serialization() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION.p(),
        Some(test_heap_snapshot_json_serialization),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotJSONSerialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION.p());
}

pub unsafe fn test_heap_snapshot_json_serialization_aborting() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    rt::scoped!(TestJSONStream, stream = TestJSONStream::with_abort_countdown(5));
    HeapSnapshot::serialize(snapshot, &raw mut stream as *mut OutputStream, HeapSnapshotSerializationFormat::JSON);
    check_gt!(TestJSONStream::size(&raw mut stream), 0, c"stream.size() > 0");
    check_eq!(0, TestJSONStream::eos_signaled(&raw mut stream), c"0 == stream.eos_signaled()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION_ABORTING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_json_serialization_aborting() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION_ABORTING.p(),
        Some(test_heap_snapshot_json_serialization_aborting),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotJSONSerializationAborting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION_ABORTING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestStatsStream {
    pub base: OutputStream,
    pub eos_signaled: i32,
    pub updates_written: i32,
    pub entries_count: u32,
    pub entries_size: u32,
    pub intervals_count: i32,
    pub first_interval_index: i32,
}

impl TestStatsStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            eos_signaled: 0,
            updates_written: 0,
            entries_count: 0,
            entries_size: 0,
            intervals_count: 0,
            first_interval_index: -1,
        };
        this.base.vptr = &raw const TEST_STATS_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OutputStream::destroy(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn end_of_stream(this: *mut Self) { (*this).eos_signaled = (*this).eos_signaled.wrapping_add(1); }

    #[inline]
    pub unsafe fn write_ascii_chunk(this: *mut Self, buffer: *mut i8, chars_written: i32) -> WriteResult {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_heap_stats_chunk(
        this: *mut Self,
        buffer: *mut HeapStatsUpdate,
        updates_written: i32,
    ) -> WriteResult {
        (*this).intervals_count = (*this).intervals_count.wrapping_add(1);
        check_4!(updates_written, c"updates_written");
        (*this).updates_written = (*this).updates_written.wrapping_add(updates_written);
        (*this).entries_count = 0;
        if (*this).first_interval_index == -1 && updates_written != 0 {
            (*this).first_interval_index = (*buffer.add(0)).index as i32;
        }
        for i in 0..updates_written {
            (*this).entries_count = (*this).entries_count.wrapping_add((*buffer.offset(i as isize)).count);
            (*this).entries_size = (*this).entries_size.wrapping_add((*buffer.offset(i as isize)).size);
        }
        WriteResult::Continue
    }

    #[inline]
    pub unsafe fn eos_signaled(this: *mut Self) -> i32 { (*this).eos_signaled }

    #[inline]
    pub unsafe fn updates_written(this: *mut Self) -> i32 { (*this).updates_written }

    #[inline]
    pub unsafe fn entries_count(this: *const Self) -> u32 { (*this).entries_count }

    #[inline]
    pub unsafe fn entries_size(this: *const Self) -> u32 { (*this).entries_size }

    #[inline]
    pub unsafe fn intervals_count(this: *const Self) -> i32 { (*this).intervals_count }

    #[inline]
    pub unsafe fn first_interval_index(this: *const Self) -> i32 { (*this).first_interval_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestStatsStreamVtable {
    pub destroy: unsafe fn(*mut TestStatsStream),
    pub delete: unsafe fn(*mut TestStatsStream),
    pub end_of_stream: unsafe fn(*mut TestStatsStream),
    pub get_chunk_size: unsafe fn(*mut TestStatsStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut TestStatsStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut TestStatsStream, *mut HeapStatsUpdate, i32) -> u32,
}

impl rt::Destroy for TestStatsStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestStatsStream) { TestStatsStream::destroy(this) }
}

pub static TEST_STATS_STREAM_VTABLE: rt::Const<(rt::VTable<TestStatsStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestStatsStreamVtable {
        destroy: TestStatsStream::destroy,
        delete: |p0| unsafe {
            TestStatsStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        end_of_stream: TestStatsStream::end_of_stream,
        get_chunk_size: |p0| unsafe { OutputStream::get_chunk_size(p0 as *mut OutputStream) },
        write_ascii_chunk: |p0, p1, p2| unsafe { TestStatsStream::write_ascii_chunk(p0, p1, p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe { TestStatsStream::write_heap_stats_chunk(p0, p1, p2) as u32 },
    },
},));

pub unsafe fn get_heap_stats_update(ret: *mut TestStatsStream, heap_profiler: *mut HeapProfiler, object_id: *mut u32) {
    *ret = TestStatsStream::new();
    let mut timestamp: isize = -1;
    let last_seen_id = HeapProfiler::get_heap_stats(heap_profiler, ret as *mut OutputStream, &raw mut timestamp);
    if !object_id.is_null() {
        *object_id = last_seen_id;
    }
    let _cmp = cmp_ne_impl_isize(-1, timestamp);
    rt::check!(_cmp, v8_fatal, c"-1 != timestamp");
    check_eq!(1, TestStatsStream::eos_signaled(ret), c"1 == stream.eos_signaled()");
}

pub unsafe fn test_heap_snapshot_objects_stats() {
    // Concurrent allocation and conservative stack scanning might break results.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    HeapProfiler::start_tracking_heap_objects(heap_profiler, false);
    // We have to call GC 6 times. In other case the garbage will be
    // the reason of flakiness.
    for _ in 0..6i32 {
        invoke_major_gc(CcTest::heap());
    }
    let mut initial_id: u32 = 0;
    {
        // Single chunk of data expected in update. Initial data.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, &raw mut initial_id));
        check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
        check_eq!(1, TestStatsStream::updates_written(stats_update), c"1 == stats_update.updates_written()");
        check_lt_2!(0, TestStatsStream::entries_size(stats_update), c"0u < stats_update.entries_size()");
        check_eq!(0, TestStatsStream::first_interval_index(stats_update), c"0 == stats_update.first_interval_index()");
    }
    // No data expected in update because nothing has happened.
    let mut same_id: u32 = 0;
    let _cmp: bool = {
        rt::temp!(t, TestStatsStream);
        get_heap_stats_update(t.p(), heap_profiler, &raw mut same_id);
        cmp_eq_impl_i32(0, TestStatsStream::updates_written(t.live()))
    };
    rt::check!(_cmp, v8_fatal, c"0 == GetHeapStatsUpdate(heap_profiler, &same_id).updates_written()");
    check_eq_2!(initial_id, same_id, c"initial_id == same_id");
    {
        let mut additional_string_id: u32 = 0;
        let _inner_scope_1 = rt::scoped(HandleScope::new(isolate));
        v8_str(c"string1".as_ptr());
        {
            // Single chunk of data with one new entry expected in update.
            rt::local!(
                TestStatsStream,
                stats_update = get_heap_stats_update(heap_profiler, &raw mut additional_string_id)
            );
            check_lt_2!(same_id, additional_string_id, c"same_id < additional_string_id");
            check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
            check_eq!(1, TestStatsStream::updates_written(stats_update), c"1 == stats_update.updates_written()");
            check_lt_2!(0, TestStatsStream::entries_size(stats_update), c"0u < stats_update.entries_size()");
            check_eq_2!(1, TestStatsStream::entries_count(stats_update), c"1u == stats_update.entries_count()");
            check_eq!(
                2,
                TestStatsStream::first_interval_index(stats_update),
                c"2 == stats_update.first_interval_index()"
            );
        }
        // No data expected in update because nothing happened.
        let mut last_id: u32 = 0;
        let _cmp: bool = {
            rt::temp!(t, TestStatsStream);
            get_heap_stats_update(t.p(), heap_profiler, &raw mut last_id);
            cmp_eq_impl_i32(0, TestStatsStream::updates_written(t.live()))
        };
        rt::check!(_cmp, v8_fatal, c"0 == GetHeapStatsUpdate(heap_profiler, &last_id).updates_written()");
        check_eq_2!(additional_string_id, last_id, c"additional_string_id == last_id");
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(isolate));
            v8_str(c"string2".as_ptr());
            let entries_size: u32;
            {
                let _inner_scope_3 = rt::scoped(HandleScope::new(isolate));
                v8_str(c"string3".as_ptr());
                v8_str(c"string4".as_ptr());
                {
                    // Single chunk of data with three new entries expected in update.
                    rt::local!(
                        TestStatsStream,
                        stats_update = get_heap_stats_update(heap_profiler, std::ptr::null_mut::<u32>())
                    );
                    check_eq!(
                        1,
                        TestStatsStream::intervals_count(stats_update),
                        c"1 == stats_update.intervals_count()"
                    );
                    check_eq!(
                        1,
                        TestStatsStream::updates_written(stats_update),
                        c"1 == stats_update.updates_written()"
                    );
                    entries_size = TestStatsStream::entries_size(stats_update);
                    let _cmp = cmp_lt_impl_lhs_u32_2(0, entries_size);
                    rt::check!(_cmp, v8_fatal, c"0u < entries_size = stats_update.entries_size()");
                    check_eq_2!(3, TestStatsStream::entries_count(stats_update), c"3u == stats_update.entries_count()");
                    check_eq!(
                        4,
                        TestStatsStream::first_interval_index(stats_update),
                        c"4 == stats_update.first_interval_index()"
                    );
                }
            }
            {
                // Single chunk of data with two left entries expected in update.
                rt::local!(
                    TestStatsStream,
                    stats_update = get_heap_stats_update(heap_profiler, std::ptr::null_mut::<u32>())
                );
                check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
                check_eq!(1, TestStatsStream::updates_written(stats_update), c"1 == stats_update.updates_written()");
                let _cmp = cmp_gt_impl_lhs_u32(entries_size, TestStatsStream::entries_size(stats_update));
                rt::check!(_cmp, v8_fatal, c"entries_size > stats_update.entries_size()");
                check_eq_2!(1, TestStatsStream::entries_count(stats_update), c"1u == stats_update.entries_count()");
                // Two strings from forth interval were released.
                check_eq!(
                    4,
                    TestStatsStream::first_interval_index(stats_update),
                    c"4 == stats_update.first_interval_index()"
                );
            }
        }
        {
            // Single chunk of data with 0 left entries expected in update.
            rt::local!(
                TestStatsStream,
                stats_update = get_heap_stats_update(heap_profiler, std::ptr::null_mut::<u32>())
            );
            check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
            check_eq!(1, TestStatsStream::updates_written(stats_update), c"1 == stats_update.updates_written()");
            check_eq_2!(0, TestStatsStream::entries_size(stats_update), c"0u == stats_update.entries_size()");
            check_eq_2!(0, TestStatsStream::entries_count(stats_update), c"0u == stats_update.entries_count()");
            // The last string from forth interval was released.
            check_eq!(
                4,
                TestStatsStream::first_interval_index(stats_update),
                c"4 == stats_update.first_interval_index()"
            );
        }
    }
    {
        // Single chunk of data with 0 left entries expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, std::ptr::null_mut::<u32>()));
        check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
        check_eq!(1, TestStatsStream::updates_written(stats_update), c"1 == stats_update.updates_written()");
        check_eq_2!(0, TestStatsStream::entries_size(stats_update), c"0u == stats_update.entries_size()");
        check_eq_2!(0, TestStatsStream::entries_count(stats_update), c"0u == stats_update.entries_count()");
        // The only string from the second interval was released.
        check_eq!(2, TestStatsStream::first_interval_index(stats_update), c"2 == stats_update.first_interval_index()");
    }
    // With conservative stack scanning disabled and with direct locals, a
    // v8::Local<v8::Array> here would be reclaimed by get_heap_stats_update.
    rt::scoped!(Persistent<Array>, array = Persistent::<Array>::with_isolate(isolate, Array::make(isolate, 0)));
    check_eq_2!(
        0,
        Array::length(Local::<Array>::arrow(&PersistentBase::<Array>::get(&raw const array.base, isolate))),
        c"0u == array.Get(isolate)->Length()"
    );
    // Force array's buffer allocation.
    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
        Local::<Array>::arrow(&PersistentBase::<Array>::get(&raw const array.base, isolate)) as *mut Object,
        LocalContext::local(env),
        2,
        Local::<Value>::from_local_number(v8_num(7.0)),
    ));
    let entries_size: u32;
    {
        // Single chunk of data with 2 entries expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, std::ptr::null_mut::<u32>()));
        check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
        check_eq!(1, TestStatsStream::updates_written(stats_update), c"1 == stats_update.updates_written()");
        entries_size = TestStatsStream::entries_size(stats_update);
        let _cmp = cmp_lt_impl_lhs_u32_2(0, entries_size);
        rt::check!(_cmp, v8_fatal, c"0u < entries_size = stats_update.entries_size()");
        // They are the array and its buffer.
        check_eq_2!(2, TestStatsStream::entries_count(stats_update), c"2u == stats_update.entries_count()");
        check_eq!(8, TestStatsStream::first_interval_index(stats_update), c"8 == stats_update.first_interval_index()");
    }
    for i in 0..100i32 {
        Maybe::<bool>::from_just_mut(&mut Object::set_u32(
            Local::<Array>::arrow(&PersistentBase::<Array>::get(&raw const array.base, isolate)) as *mut Object,
            LocalContext::local(env),
            i as u32,
            Local::<Value>::from_local_number(v8_num(i as f64)),
        ));
    }
    {
        // Single chunk of data with 1 entry expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, std::ptr::null_mut::<u32>()));
        check_eq!(1, TestStatsStream::intervals_count(stats_update), c"1 == stats_update.intervals_count()");
        // The first interval was changed because old buffer was collected.
        // The second interval was changed because new buffer was allocated.
        check_eq!(2, TestStatsStream::updates_written(stats_update), c"2 == stats_update.updates_written()");
        check_lt_2!(
            entries_size,
            TestStatsStream::entries_size(stats_update),
            c"entries_size < stats_update.entries_size()"
        );
        check_eq_2!(2, TestStatsStream::entries_count(stats_update), c"2u == stats_update.entries_count()");
        check_eq!(8, TestStatsStream::first_interval_index(stats_update), c"8 == stats_update.first_interval_index()");
    }
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_OBJECTS_STATS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_objects_stats() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_OBJECTS_STATS.p(),
        Some(test_heap_snapshot_objects_stats),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotObjectsStats".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_OBJECTS_STATS.p());
}

pub unsafe fn test_heap_object_ids() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let length: i32 = 10;
    rt::local!(objects, [Local<Object>; 10]);
    rt::construct_array(objects as *mut Local<Object>, rt::len(objects), |e_1| *e_1 = Local::<Object>::new());
    rt::local!(ids, [u32; 10]);
    HeapProfiler::start_tracking_heap_objects(heap_profiler, false);
    for i in 0..length {
        *(objects as *mut Local<Object>).offset(i as isize) = Object::make(isolate);
    }
    {
        rt::temp!(t, TestStatsStream);
        get_heap_stats_update(t.p(), heap_profiler, std::ptr::null_mut::<u32>());
        t.live();
    }
    for i in 0..length {
        let id = HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local_object(*(objects as *mut Local<Object>).offset(i as isize)),
        );
        check_ne!(id, c"v8::HeapProfiler::kUnknownObjectId != id");
        *(ids as *mut u32).offset(i as isize) = id;
    }
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
    invoke_memory_reducing_major_gcs(CcTest::heap());
    for i in 0..length {
        let id = HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local_object(*(objects as *mut Local<Object>).offset(i as isize)),
        );
        check_eq_2!(*(ids as *mut u32).offset(i as isize), id, c"ids[i] == id");
        let obj = HeapProfiler::find_object_by_id(heap_profiler, *(ids as *mut u32).offset(i as isize));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<Object>::arrow((objects as *mut Local<Object>).offset(i as isize)) as *const Value,
                LocalContext::local(env),
                obj
            )),
            c"objects[i]->Equals(env.local(), obj).FromJust()"
        );
    }
    HeapProfiler::clear_object_ids(heap_profiler);
    for i in 0..length {
        let id = HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local_object(*(objects as *mut Local<Object>).offset(i as isize)),
        );
        let _cmp = cmp_eq_impl_3(HeapProfiler::UNKNOWN_OBJECT_ID, id);
        rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == id");
        let obj = HeapProfiler::find_object_by_id(heap_profiler, *(ids as *mut u32).offset(i as isize));
        check!(obj.base.base.is_empty(), c"obj.IsEmpty()");
    }
}

pub static REGISTER_TEST_HEAP_OBJECT_IDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_object_ids() {
    CcTest::construct(
        REGISTER_TEST_HEAP_OBJECT_IDS.p(),
        Some(test_heap_object_ids),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapObjectIds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_OBJECT_IDS.p());
}

pub unsafe fn check_children_ids(
    snapshot: *const HeapSnapshot,
    node: *const HeapGraphNode,
    level_: i32,
    max_level: i32,
) {
    if level_ > max_level {
        return;
    }
    let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(
        node,
        HeapSnapshot::get_node_by_id(snapshot, HeapGraphNode::get_id(node)),
    );
    rt::check!(_cmp, v8_fatal, c"node == snapshot->GetNodeById(node->GetId())");
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(node);
    while i < count {
        let prop = HeapGraphNode::get_child(node, i);
        let child = HeapSnapshot::get_node_by_id(
            snapshot,
            HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop)),
        );
        check_eq_2!(
            HeapGraphNode::get_id(v8_profiler::HeapGraphEdge::get_to_node(prop)),
            HeapGraphNode::get_id(child),
            c"prop->GetToNode()->GetId() == child->GetId()"
        );
        let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(v8_profiler::HeapGraphEdge::get_to_node(prop), child);
        rt::check!(_cmp, v8_fatal, c"prop->GetToNode() == child");
        check_children_ids(snapshot, child, level_.wrapping_add(1), max_level);
        i += 1;
    }
}

pub unsafe fn test_heap_snapshot_get_node_by_id() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let root = HeapSnapshot::get_root(snapshot);
    check_children_ids(snapshot, root, 0, 3);
    // Check a big id, which should not exist yet.
    check!(HeapSnapshot::get_node_by_id(snapshot, 0x1000000).is_null(), c"!snapshot->GetNodeById(0x1000000UL)");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_GET_NODE_BY_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_get_node_by_id() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_GET_NODE_BY_ID.p(),
        Some(test_heap_snapshot_get_node_by_id),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotGetNodeById".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_GET_NODE_BY_ID.p());
}

pub unsafe fn test_heap_snapshot_get_snapshot_object_id() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"globalObject = {};\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_object = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"globalObject".as_ptr(),
    );
    check_2!(global_object, c"global_object");
    let global_object_handle = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"globalObject".as_ptr())),
    ));
    check!(!global_object_handle.base.base.is_empty(), c"!globalObjectHandle.IsEmpty()");
    check!(Value::is_object(Local::<Value>::arrow(&raw const global_object_handle)), c"globalObjectHandle->IsObject()");
    let id = HeapProfiler::get_object_id(heap_profiler, global_object_handle);
    check_ne!(id, c"v8::HeapProfiler::kUnknownObjectId != id");
    check_eq_2!(id, HeapGraphNode::get_id(global_object), c"id == global_object->GetId()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_GET_SNAPSHOT_OBJECT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_get_snapshot_object_id() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_GET_SNAPSHOT_OBJECT_ID.p(),
        Some(test_heap_snapshot_get_snapshot_object_id),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotGetSnapshotObjectId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_GET_SNAPSHOT_OBJECT_ID.p());
}

pub unsafe fn test_heap_snapshot_unknown_snapshot_object_id() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"globalObject = {};\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let node = HeapSnapshot::get_node_by_id(snapshot, HeapProfiler::UNKNOWN_OBJECT_ID);
    check!(node.is_null(), c"!node");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_UNKNOWN_SNAPSHOT_OBJECT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_unknown_snapshot_object_id() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_UNKNOWN_SNAPSHOT_OBJECT_ID.p(),
        Some(test_heap_snapshot_unknown_snapshot_object_id),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotUnknownSnapshotObjectId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_UNKNOWN_SNAPSHOT_OBJECT_ID.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestActivityControl {
    pub base: ActivityControl,
    pub done: i32,
    pub total: i32,
    pub abort_count: i32,
    pub reported_finish: bool,
}

impl TestActivityControl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ActivityControl::destroy(this as *mut ActivityControl); }

    #[inline]
    pub unsafe fn new(abort_count: i32) -> Self {
        let mut this = Self { base: ActivityControl::new(), done: 0, total: 0, abort_count, reported_finish: false };
        this.base.vptr = &raw const TEST_ACTIVITY_CONTROL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn report_progress_value(this: *mut Self, done: u32, total: u32) -> ControlOption {
        (*this).done = done as i32;
        (*this).total = total as i32;
        check_le_2!((*this).done, (*this).total, c"done_ <= total_");
        if (*this).done == (*this).total {
            check!(!(*this).reported_finish, c"!reported_finish_");
            (*this).reported_finish = true;
        }
        (*this).abort_count = (*this).abort_count.wrapping_sub(1);
        if (*this).abort_count != 0 { ControlOption::Continue } else { ControlOption::Abort }
    }

    #[inline]
    pub unsafe fn done(this: *mut Self) -> i32 { (*this).done }

    #[inline]
    pub unsafe fn total(this: *mut Self) -> i32 { (*this).total }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestActivityControlVtable {
    pub destroy: unsafe fn(*mut TestActivityControl),
    pub delete: unsafe fn(*mut TestActivityControl),
    pub report_progress_value: unsafe fn(*mut TestActivityControl, u32, u32) -> u32,
}

pub static TEST_ACTIVITY_CONTROL_VTABLE: rt::Const<(rt::VTable<TestActivityControlVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestActivityControlVtable {
            destroy: TestActivityControl::destroy,
            delete: |p0| unsafe {
                TestActivityControl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            report_progress_value: |p0, p1, p2| unsafe {
                TestActivityControl::report_progress_value(p0, p1, p2) as u32
            },
        },
    },));

pub unsafe fn test_take_heap_snapshot_aborting() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let snapshots_count = HeapProfiler::get_snapshot_count(heap_profiler);
    let mut aborting_control = TestActivityControl::new(1);
    let no_snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        &raw mut aborting_control as *mut ActivityControl,
        std::ptr::null_mut::<HeapProfilerContextNameResolver>(),
        true,
        false,
    );
    check!(no_snapshot.is_null(), c"!no_snapshot");
    check_eq!(
        snapshots_count,
        HeapProfiler::get_snapshot_count(heap_profiler),
        c"snapshots_count == heap_profiler->GetSnapshotCount()"
    );
    check_gt!(
        TestActivityControl::total(&raw mut aborting_control),
        TestActivityControl::done(&raw mut aborting_control),
        c"aborting_control.total() > aborting_control.done()"
    );
    let mut control = TestActivityControl::new(-1); // Don't abort.
    let snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        &raw mut control as *mut ActivityControl,
        std::ptr::null_mut::<HeapProfilerContextNameResolver>(),
        true,
        false,
    );
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_2!(snapshot, c"snapshot");
    check_eq!(
        snapshots_count.wrapping_add(1),
        HeapProfiler::get_snapshot_count(heap_profiler),
        c"snapshots_count + 1 == heap_profiler->GetSnapshotCount()"
    );
    check_eq!(
        TestActivityControl::total(&raw mut control),
        TestActivityControl::done(&raw mut control),
        c"control.total() == control.done()"
    );
    check_gt!(TestActivityControl::total(&raw mut control), 0, c"control.total() > 0");
}

pub static REGISTER_TEST_TAKE_HEAP_SNAPSHOT_ABORTING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_take_heap_snapshot_aborting() {
    CcTest::construct(
        REGISTER_TEST_TAKE_HEAP_SNAPSHOT_ABORTING.p(),
        Some(test_take_heap_snapshot_aborting),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TakeHeapSnapshotAborting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TAKE_HEAP_SNAPSHOT_ABORTING.p());
}

pub unsafe fn test_take_heap_snapshot_report_finish_once() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let mut control = TestActivityControl::new(-1);
    let snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        &raw mut control as *mut ActivityControl,
        std::ptr::null_mut::<HeapProfilerContextNameResolver>(),
        true,
        false,
    );
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_eq!(
        TestActivityControl::total(&raw mut control),
        TestActivityControl::done(&raw mut control),
        c"control.total() == control.done()"
    );
    check_gt!(TestActivityControl::total(&raw mut control), 0, c"control.total() > 0");
}

pub static REGISTER_TEST_TAKE_HEAP_SNAPSHOT_REPORT_FINISH_ONCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_take_heap_snapshot_report_finish_once() {
    CcTest::construct(
        REGISTER_TEST_TAKE_HEAP_SNAPSHOT_REPORT_FINISH_ONCE.p(),
        Some(test_take_heap_snapshot_report_finish_once),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TakeHeapSnapshotReportFinishOnce".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TAKE_HEAP_SNAPSHOT_REPORT_FINISH_ONCE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder {
    pub base: PersistentHandleVisitor,
    pub isolate: *mut Isolate,
    pub graph: *mut EmbedderGraph,
    pub classid_to_group: [*mut EmbedderGraphNode; 3],
}

impl EmbedderGraphBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PersistentHandleVisitor::destroy(this as *mut PersistentHandleVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderNode {
    pub base: EmbedderGraphNode,
    pub name: *const i8,
    pub size: usize,
}

impl EmbedderGraphBuilderNode {
    #[inline]
    pub unsafe fn new(name: *const i8, size: usize) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), name, size };
        this.base.vptr = &raw const EMBEDDER_GRAPH_BUILDER_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// v8::EmbedderGraph::Node
    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn size_in_bytes(this: *mut Self) -> usize { (*this).size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilderNode),
    pub delete: unsafe fn(*mut EmbedderGraphBuilderNode),
    pub name: unsafe fn(*mut EmbedderGraphBuilderNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderGraphBuilderNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderGraphBuilderNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderGraphBuilderNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderGraphBuilderNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderGraphBuilderNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderGraphBuilderNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderGraphBuilderNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderGraphBuilderNode) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderGroup {
    pub base: EmbedderGraphBuilderNode,
}

impl EmbedderGraphBuilderGroup {
    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self { base: EmbedderGraphBuilderNode::new(name, 0) };
        this.base.base.vptr = &raw const EMBEDDER_GRAPH_BUILDER_GROUP_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// v8::EmbedderGraph::EmbedderNode
    #[inline]
    pub unsafe fn is_root_node(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderGroupVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilderGroup),
    pub delete: unsafe fn(*mut EmbedderGraphBuilderGroup),
    pub name: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderGraphBuilderGroup) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderGraphBuilderGroup) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderGraphBuilderGroup) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderGraphBuilderGroup) -> u8,
    pub get_address: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *const rt::c_void,
}

impl EmbedderGraphBuilderNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderGraphNode::destroy(this as *mut EmbedderGraphNode); }
}

pub static EMBEDDER_GRAPH_BUILDER_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilderNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphBuilderNodeVtable {
            destroy: EmbedderGraphBuilderNode::destroy,
            delete: |p0| unsafe {
                EmbedderGraphBuilderNode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: EmbedderGraphBuilderNode::name,
            size_in_bytes: EmbedderGraphBuilderNode::size_in_bytes,
            wrapper_node: |p0| unsafe { EmbedderGraphNode::wrapper_node(p0 as *mut EmbedderGraphNode) },
            is_root_node: |p0| unsafe { EmbedderGraphNode::is_root_node(p0 as *mut EmbedderGraphNode) },
            is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
            name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
            get_native_object: |p0| unsafe { EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode) },
            get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
            get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
        },
    },));

impl EmbedderGraphBuilderGroup {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderGraphBuilderNode::destroy(this as *mut EmbedderGraphBuilderNode); }
}

pub static EMBEDDER_GRAPH_BUILDER_GROUP_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilderGroupVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphBuilderGroupVtable {
            destroy: EmbedderGraphBuilderGroup::destroy,
            delete: |p0| unsafe {
                EmbedderGraphBuilderGroup::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: |p0| unsafe { EmbedderGraphBuilderNode::name(p0 as *mut EmbedderGraphBuilderNode) },
            size_in_bytes: |p0| unsafe { EmbedderGraphBuilderNode::size_in_bytes(p0 as *mut EmbedderGraphBuilderNode) },
            wrapper_node: |p0| unsafe { EmbedderGraphNode::wrapper_node(p0 as *mut EmbedderGraphNode) },
            is_root_node: EmbedderGraphBuilderGroup::is_root_node,
            is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
            name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
            get_native_object: |p0| unsafe { EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode) },
            get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
            get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
        },
    },));

impl EmbedderGraphBuilder {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, graph: *mut EmbedderGraph) -> Self {
        let mut this = Self {
            base: PersistentHandleVisitor::new(),
            isolate,
            graph,
            classid_to_group: rt::room!([*mut EmbedderGraphNode; 3]),
        };
        this.base.vptr = &raw const EMBEDDER_GRAPH_BUILDER_VTABLE.0.0.slots as *const rt::Table;
        this.classid_to_group[0] = std::ptr::null_mut::<EmbedderGraphNode>();
        this.classid_to_group[1] = EmbedderGraphImpl::add_node(
            graph as *mut EmbedderGraphImpl,
            UniquePtrEmbedderGraphNode::from_unique_ptr_embedder_graph_builder_group(
                &mut rt::scoped(UniquePtrEmbedderGraphBuilderGroup::with_p(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilderGroup>()) as *mut EmbedderGraphBuilderGroup,
                    EmbedderGraphBuilderGroup::new(c"aaa-group".as_ptr()),
                )))
                .0,
            ),
        );
        this.classid_to_group[2] = EmbedderGraphImpl::add_node(
            graph as *mut EmbedderGraphImpl,
            UniquePtrEmbedderGraphNode::from_unique_ptr_embedder_graph_builder_group(
                &mut rt::scoped(UniquePtrEmbedderGraphBuilderGroup::with_p(rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphBuilderGroup>()) as *mut EmbedderGraphBuilderGroup,
                    EmbedderGraphBuilderGroup::new(c"ccc-group".as_ptr()),
                )))
                .0,
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn build_embedder_graph(isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
        let mut builder = Self::new(isolate, graph);
        GlobalHandles::iterate_all_roots_for_testing(
            isolate::Isolate::global_handles(isolate as *const isolate::Isolate),
            &raw mut builder as *mut PersistentHandleVisitor,
        );
    }

    #[inline]
    pub unsafe fn visit_persistent_handle(this: *mut Self, value: *mut Persistent<Value>, class_id: u16) {
        let wrapper = Local::<Value>::make_persistent_base((*this).isolate, value as *const PersistentBase<Value>);
        if class_id == 1 {
            if Value::is_string(Local::<Value>::arrow(&raw const wrapper)) {
                rt::object!(utf8 = Utf8Value::construct(CcTest::isolate(), wrapper));
                let node: *mut EmbedderGraphNode =
                    EmbedderGraphImpl::v8_node((*this).graph as *mut EmbedderGraphImpl, &raw const wrapper);
                let group = (*this).classid_to_group[1];
                EmbedderGraphImpl::add_edge(
                    (*this).graph as *mut EmbedderGraphImpl,
                    node,
                    group,
                    std::ptr::null::<i8>(),
                );
                EmbedderGraphImpl::add_edge(
                    (*this).graph as *mut EmbedderGraphImpl,
                    group,
                    node,
                    std::ptr::null::<i8>(),
                );
            }
        } else if class_id == 2 {
            if Value::is_string(Local::<Value>::arrow(&raw const wrapper)) {
                rt::object!(utf8 = Utf8Value::construct(CcTest::isolate(), wrapper));
                let node: *mut EmbedderGraphNode =
                    EmbedderGraphImpl::v8_node((*this).graph as *mut EmbedderGraphImpl, &raw const wrapper);
                let group = (*this).classid_to_group[2];
                EmbedderGraphImpl::add_edge(
                    (*this).graph as *mut EmbedderGraphImpl,
                    node,
                    group,
                    std::ptr::null::<i8>(),
                );
                EmbedderGraphImpl::add_edge(
                    (*this).graph as *mut EmbedderGraphImpl,
                    group,
                    node,
                    std::ptr::null::<i8>(),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilder),
    pub delete: unsafe fn(*mut EmbedderGraphBuilder),
    pub visit_persistent_handle: unsafe fn(*mut EmbedderGraphBuilder, *mut Persistent<Value>, u16),
}

pub static EMBEDDER_GRAPH_BUILDER_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphBuilderVtable {
            destroy: EmbedderGraphBuilder::destroy,
            delete: |p0| unsafe {
                EmbedderGraphBuilder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_persistent_handle: EmbedderGraphBuilder::visit_persistent_handle,
        },
    },));

pub unsafe fn get_node(
    parent: *const HeapGraphNode,
    type_: HeapGraphNodeType,
    name: *const i8,
) -> *const HeapGraphNode {
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(parent);
    while i < count {
        let node = v8_profiler::HeapGraphEdge::get_to_node(HeapGraphNode::get_child(parent, i));
        if HeapGraphNode::get_type(node) == type_ && strcmp(name, get_name(node)) == 0 {
            return node;
        }
        i += 1;
    }
    std::ptr::null::<HeapGraphNode>()
}

pub unsafe fn test_heap_snapshot_retained_object_info() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(EmbedderGraphBuilder::build_embedder_graph),
        std::ptr::null_mut::<rt::c_void>(),
    );
    rt::scoped!(Persistent<String>, p_aaa = Persistent::<String>::with_isolate(isolate, v8_str(c"AAA".as_ptr())));
    PersistentBase::<String>::set_wrapper_class_id(&raw mut p_aaa.base, 1);
    rt::scoped!(Persistent<String>, p_bbb = Persistent::<String>::with_isolate(isolate, v8_str(c"BBB".as_ptr())));
    PersistentBase::<String>::set_wrapper_class_id(&raw mut p_bbb.base, 1);
    rt::scoped!(Persistent<String>, p_ccc = Persistent::<String>::with_isolate(isolate, v8_str(c"CCC".as_ptr())));
    PersistentBase::<String>::set_wrapper_class_id(&raw mut p_ccc.base, 2);
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let gc_roots = get_node(HeapSnapshot::get_root(snapshot), HeapGraphNodeType::Synthetic, c"(GC roots)".as_ptr());
    check_not_null!(gc_roots, c"(gc_roots) != nullptr");
    let native_group_aaa = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"aaa-group".as_ptr());
    check_not_null!(native_group_aaa, c"(native_group_aaa) != nullptr");
    let native_group_ccc = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"ccc-group".as_ptr());
    check_not_null!(native_group_ccc, c"(native_group_ccc) != nullptr");
    let n_aaa = get_node(native_group_aaa, HeapGraphNodeType::String, c"AAA".as_ptr());
    check_2!(n_aaa, c"n_AAA");
    let n_bbb = get_node(native_group_aaa, HeapGraphNodeType::String, c"BBB".as_ptr());
    check_2!(n_bbb, c"n_BBB");
    let n_ccc = get_node(native_group_ccc, HeapGraphNodeType::String, c"CCC".as_ptr());
    check_2!(n_ccc, c"n_CCC");
    let _cmp =
        cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(native_group_aaa, get_child_by_name(n_aaa, c"aaa-group".as_ptr()));
    rt::check!(_cmp, v8_fatal, c"native_group_aaa == GetChildByName(n_AAA, \"aaa-group\")");
    let _cmp =
        cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(native_group_aaa, get_child_by_name(n_bbb, c"aaa-group".as_ptr()));
    rt::check!(_cmp, v8_fatal, c"native_group_aaa == GetChildByName(n_BBB, \"aaa-group\")");
    let _cmp =
        cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(native_group_ccc, get_child_by_name(n_ccc, c"ccc-group".as_ptr()));
    rt::check!(_cmp, v8_fatal, c"native_group_ccc == GetChildByName(n_CCC, \"ccc-group\")");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_RETAINED_OBJECT_INFO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_retained_object_info() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_RETAINED_OBJECT_INFO.p(),
        Some(test_heap_snapshot_retained_object_info),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotRetainedObjectInfo".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_RETAINED_OBJECT_INFO.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularNode {
    pub base: EmbedderGraphNode,
    pub name: *const i8,
    pub size: usize,
    pub native_object: *mut rt::c_void,
    pub wrapper_node: *mut EmbedderGraphNode,
}

impl RegularNode {
    #[inline]
    pub unsafe fn new(
        native_object: *mut rt::c_void,
        name: *const i8,
        size: usize,
        wrapper_node: *mut EmbedderGraphNode,
    ) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), name, size, native_object, wrapper_node };
        this.base.vptr = &raw const REGULAR_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// v8::EmbedderGraph::Node
    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn size_in_bytes(this: *mut Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn wrapper_node(this: *mut Self) -> *mut EmbedderGraphNode { (*this).wrapper_node }

    #[inline]
    pub unsafe fn get_native_object(this: *mut Self) -> *mut rt::c_void {
        if !(*this).native_object.is_null() { (*this).native_object } else { this as *mut rt::c_void }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularNodeVtable {
    pub destroy: unsafe fn(*mut RegularNode),
    pub delete: unsafe fn(*mut RegularNode),
    pub name: unsafe fn(*mut RegularNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut RegularNode) -> usize,
    pub wrapper_node: unsafe fn(*mut RegularNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut RegularNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut RegularNode) -> bool,
    pub name_prefix: unsafe fn(*mut RegularNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut RegularNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut RegularNode) -> u8,
    pub get_address: unsafe fn(*mut RegularNode) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootNode {
    pub base: RegularNode,
}

impl RootNode {
    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self {
            base: RegularNode::new(
                std::ptr::null_mut::<rt::c_void>(),
                name,
                0,
                std::ptr::null_mut::<EmbedderGraphNode>(),
            ),
        };
        this.base.base.vptr = &raw const ROOT_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// v8::EmbedderGraph::EmbedderNode
    #[inline]
    pub unsafe fn is_root_node(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootNodeVtable {
    pub destroy: unsafe fn(*mut RootNode),
    pub delete: unsafe fn(*mut RootNode),
    pub name: unsafe fn(*mut RootNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut RootNode) -> usize,
    pub wrapper_node: unsafe fn(*mut RootNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut RootNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut RootNode) -> bool,
    pub name_prefix: unsafe fn(*mut RootNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut RootNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut RootNode) -> u8,
    pub get_address: unsafe fn(*mut RootNode) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildParameter {
    pub wrapper: *mut Persistent<String>,
    pub native1: *mut rt::c_void,
    pub native2: *mut rt::c_void,
}

impl RegularNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderGraphNode::destroy(this as *mut EmbedderGraphNode); }
}

pub static REGULAR_NODE_VTABLE: rt::Const<(rt::VTable<RegularNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegularNodeVtable {
        destroy: RegularNode::destroy,
        delete: |p0| unsafe {
            RegularNode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: RegularNode::name,
        size_in_bytes: RegularNode::size_in_bytes,
        wrapper_node: RegularNode::wrapper_node,
        is_root_node: |p0| unsafe { EmbedderGraphNode::is_root_node(p0 as *mut EmbedderGraphNode) },
        is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
        name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
        get_native_object: RegularNode::get_native_object,
        get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
        get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
    },
},));

impl RootNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegularNode::destroy(this as *mut RegularNode); }
}

pub static ROOT_NODE_VTABLE: rt::Const<(rt::VTable<RootNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootNodeVtable {
        destroy: RootNode::destroy,
        delete: |p0| unsafe {
            RootNode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| unsafe { RegularNode::name(p0 as *mut RegularNode) },
        size_in_bytes: |p0| unsafe { RegularNode::size_in_bytes(p0 as *mut RegularNode) },
        wrapper_node: |p0| unsafe { RegularNode::wrapper_node(p0 as *mut RegularNode) },
        is_root_node: RootNode::is_root_node,
        is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
        name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
        get_native_object: |p0| unsafe { RegularNode::get_native_object(p0 as *mut RegularNode) },
        get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
        get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
    },
},));

impl EmbedderGraphBuilderForNativeSnapshotObjectId {
    #[inline]
    pub unsafe fn build_embedder_graph(isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
        let parameter = data as *mut BuildParameter;
        let local_str =
            Local::<String>::make_persistent_base(isolate, (*parameter).wrapper as *const PersistentBase<String>);
        let v8_node: *mut EmbedderGraphNode =
            EmbedderGraphImpl::v8_node(graph as *mut EmbedderGraphImpl, &local_str.as_value());
        check!(
            !((**(v8_node as *const *const EmbedderGraphNodeVtable)).is_embedder_node)(v8_node),
            c"!v8_node->IsEmbedderNode()"
        );
        let root_node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
            graph as *mut EmbedderGraphImpl,
            UniquePtrEmbedderGraphNode::from_unique_ptr_root_node(
                &mut rt::scoped(UniquePtrRootNode::with_p(rt::new_at(
                    rt::operator_new(size_of::<RootNode>()) as *mut RootNode,
                    RootNode::new(c"root".as_ptr()),
                )))
                .0,
            ),
        );
        let non_merged_node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
            graph as *mut EmbedderGraphImpl,
            UniquePtrEmbedderGraphNode::from_unique_ptr::<UniquePtrRegularNode, RegularNode>(
                &mut rt::scoped(UniquePtrRegularNode::with_p(rt::new_at(
                    rt::operator_new(size_of::<RegularNode>()) as *mut RegularNode,
                    RegularNode::new(
                        (*parameter).native1,
                        c"non-merged".as_ptr(),
                        0,
                        std::ptr::null_mut::<EmbedderGraphNode>(),
                    ),
                )))
                .0,
            ),
        );
        let merged_node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
            graph as *mut EmbedderGraphImpl,
            UniquePtrEmbedderGraphNode::from_unique_ptr::<UniquePtrRegularNode, RegularNode>(
                &mut rt::scoped(UniquePtrRegularNode::with_p(rt::new_at(
                    rt::operator_new(size_of::<RegularNode>()) as *mut RegularNode,
                    RegularNode::new((*parameter).native2, c"merged".as_ptr(), 0, v8_node),
                )))
                .0,
            ),
        );
        EmbedderGraphImpl::add_edge(
            graph as *mut EmbedderGraphImpl,
            root_node,
            non_merged_node,
            std::ptr::null::<i8>(),
        );
        EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, root_node, merged_node, std::ptr::null::<i8>());
    }
}

pub unsafe fn test_native_snapshot_object_id() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    rt::scoped!(Persistent<String>, wrapper = Persistent::<String>::with_isolate(isolate, v8_str(c"wrapper".as_ptr())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut parameter = BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph),
        &raw mut parameter as *mut rt::c_void,
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let non_merged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native1 as *mut rt::c_void);
    check_ne!(non_merged_id, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    let merged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void);
    check_ne!(merged_id, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    check_ne_4!(non_merged_id, merged_id, c"non_merged_id != merged_id");
    let non_merged_node = HeapSnapshot::get_node_by_id(snapshot, non_merged_id);
    check_not_null!(non_merged_node, c"(non_merged_node) != nullptr");
    let merged_node = HeapSnapshot::get_node_by_id(snapshot, merged_id);
    check_not_null!(merged_node, c"(merged_node) != nullptr");
    HeapProfiler::clear_object_ids(heap_profiler);
    let _cmp = cmp_eq_impl_3(
        HeapProfiler::UNKNOWN_OBJECT_ID,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut native1 as *mut rt::c_void),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native1)");
    let _cmp = cmp_eq_impl_3(
        HeapProfiler::UNKNOWN_OBJECT_ID,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native2)");
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID.p(),
        Some(test_native_snapshot_object_id),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID.p());
}

pub unsafe fn test_native_snapshot_object_id_moving() {
    // Required to allow moving specific objects.
    rt::object!(manual_gc_scope = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut isolate::Isolate));
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    // Concurrent allocation writes page flags in a racy way.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    rt::scoped!(Persistent<String>, wrapper = Persistent::<String>::with_isolate(isolate, v8_str(c"wrapper".as_ptr())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut parameter = BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph),
        &raw mut parameter as *mut rt::c_void,
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let mut non_merged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native1 as *mut rt::c_void);
    check_ne!(non_merged_id, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    let mut merged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void);
    check_ne!(merged_id, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    check_ne_4!(non_merged_id, merged_id, c"non_merged_id != merged_id");
    let non_merged_node = HeapSnapshot::get_node_by_id(snapshot, non_merged_id);
    check_not_null!(non_merged_node, c"(non_merged_node) != nullptr");
    let merged_node = HeapSnapshot::get_node_by_id(snapshot, merged_id);
    check_not_null!(merged_node, c"(merged_node) != nullptr");
    {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let local = Local::<String>::make_persistent_base(isolate, &raw const wrapper.base);
        let internal = cast::<DirectHandle<string::String>, DirectHandle<string::String>, string::String, string::String>(
            Utils::open_direct_handle_string(Local::<String>::deref(&Local::<String>::cast_2(local))),
        );
        force_evacuation_candidate(NormalPage::from_heap_object(internal.deref().base));
    }
    invoke_major_gc(CcTest::heap());
    non_merged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native1 as *mut rt::c_void);
    check_ne!(non_merged_id, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    merged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void);
    check_ne!(merged_id, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    check_ne_4!(non_merged_id, merged_id, c"non_merged_id != merged_id");
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_MOVING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id_moving() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_MOVING.p(),
        Some(test_native_snapshot_object_id_moving),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectIdMoving".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_MOVING.p());
}

pub unsafe fn test_native_snapshot_object_id_replaced() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    rt::scoped!(Persistent<String>, wrapper = Persistent::<String>::with_isolate(isolate, v8_str(c"wrapper".as_ptr())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut replacement: i32 = 0;
    let mut parameter = BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    let callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)> =
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph);
    HeapProfiler::add_build_embedder_graph_callback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
    check!(
        validate_snapshot(HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let wrapper_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void);
    check_ne!(wrapper_id, c"v8::HeapProfiler::kUnknownObjectId != wrapper_id");
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local(PersistentBase::<String>::get(&raw const wrapper.base, isolate))
        ),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    check!(
        validate_snapshot(HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void),
        c"wrapper_id == heap_profiler->GetObjectId(&native2)"
    );
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local(PersistentBase::<String>::get(&raw const wrapper.base, isolate))
        ),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    parameter.native2 = &raw mut replacement as *mut rt::c_void;
    check!(
        validate_snapshot(HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut replacement as *mut rt::c_void),
        c"wrapper_id == heap_profiler->GetObjectId(&replacement)"
    );
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local(PersistentBase::<String>::get(&raw const wrapper.base, isolate))
        ),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    let _cmp = cmp_eq_impl_3(
        HeapProfiler::UNKNOWN_OBJECT_ID,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native2)");
    HeapProfiler::remove_build_embedder_graph_callback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
    check!(
        validate_snapshot(HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let _cmp = cmp_eq_impl_3(
        HeapProfiler::UNKNOWN_OBJECT_ID,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut replacement as *mut rt::c_void),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&replacement)");
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_REPLACED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id_replaced() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_REPLACED.p(),
        Some(test_native_snapshot_object_id_replaced),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectIdReplaced".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_REPLACED.p());
}

pub unsafe fn test_native_snapshot_object_id_unmerged() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    rt::scoped!(Persistent<String>, wrapper = Persistent::<String>::with_isolate(isolate, v8_str(c"wrapper".as_ptr())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut replacement: i32 = 0;
    let mut parameter = BuildParameter {
        wrapper: &raw mut wrapper,
        native1: &raw mut native1 as *mut rt::c_void,
        native2: &raw mut native2 as *mut rt::c_void,
    };
    let callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)> =
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph);
    HeapProfiler::add_build_embedder_graph_callback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
    check!(
        validate_snapshot(HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let wrapper_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void);
    check_ne!(wrapper_id, c"v8::HeapProfiler::kUnknownObjectId != wrapper_id");
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local(PersistentBase::<String>::get(&raw const wrapper.base, isolate))
        ),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    // The old native object stays in the graph without its former wrapper.
    parameter.native1 = &raw mut native2 as *mut rt::c_void;
    parameter.native2 = &raw mut replacement as *mut rt::c_void;
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let unmerged_id = HeapProfiler::get_object_id_void(heap_profiler, &raw mut native2 as *mut rt::c_void);
    check_ne!(unmerged_id, c"v8::HeapProfiler::kUnknownObjectId != unmerged_id");
    check_ne_4!(wrapper_id, unmerged_id, c"wrapper_id != unmerged_id");
    check_not_null!(
        HeapSnapshot::get_node_by_id(snapshot, unmerged_id),
        c"(snapshot->GetNodeById(unmerged_id)) != nullptr"
    );
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id_void(heap_profiler, &raw mut replacement as *mut rt::c_void),
        c"wrapper_id == heap_profiler->GetObjectId(&replacement)"
    );
    check_eq_2!(
        wrapper_id,
        HeapProfiler::get_object_id(
            heap_profiler,
            Local::<Value>::from_local(PersistentBase::<String>::get(&raw const wrapper.base, isolate))
        ),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    check_not_null!(
        HeapSnapshot::get_node_by_id(snapshot, wrapper_id),
        c"(snapshot->GetNodeById(wrapper_id)) != nullptr"
    );
    HeapProfiler::remove_build_embedder_graph_callback(heap_profiler, callback, &raw mut parameter as *mut rt::c_void);
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_UNMERGED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id_unmerged() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_UNMERGED.p(),
        Some(test_native_snapshot_object_id_unmerged),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NativeSnapshotObjectIdUnmerged".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_UNMERGED.p());
}

pub unsafe fn test_delete_all_heap_snapshots() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
    check_2!(
        HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()),
        c"heap_profiler->TakeHeapSnapshot()"
    );
    check_eq!(1, HeapProfiler::get_snapshot_count(heap_profiler), c"1 == heap_profiler->GetSnapshotCount()");
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
    check_2!(
        HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()),
        c"heap_profiler->TakeHeapSnapshot()"
    );
    check_2!(
        HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()),
        c"heap_profiler->TakeHeapSnapshot()"
    );
    check_eq!(2, HeapProfiler::get_snapshot_count(heap_profiler), c"2 == heap_profiler->GetSnapshotCount()");
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
}

pub static REGISTER_TEST_DELETE_ALL_HEAP_SNAPSHOTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_all_heap_snapshots() {
    CcTest::construct(
        REGISTER_TEST_DELETE_ALL_HEAP_SNAPSHOTS.p(),
        Some(test_delete_all_heap_snapshots),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"DeleteAllHeapSnapshots".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_ALL_HEAP_SNAPSHOTS.p());
}

pub unsafe fn find_heap_snapshot(profiler: *mut HeapProfiler, snapshot: *const HeapSnapshot) -> bool {
    let length = HeapProfiler::get_snapshot_count(profiler);
    for i in 0..length {
        if snapshot == HeapProfiler::get_heap_snapshot(profiler, i) {
            return true;
        }
    }
    false
}

pub unsafe fn test_delete_heap_snapshot() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
    let s1 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check_2!(s1, c"s1");
    check_eq!(1, HeapProfiler::get_snapshot_count(heap_profiler), c"1 == heap_profiler->GetSnapshotCount()");
    check!(find_heap_snapshot(heap_profiler, s1), c"FindHeapSnapshot(heap_profiler, s1)");
    HeapSnapshot::delete(s1 as *mut HeapSnapshot);
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
    check!(!find_heap_snapshot(heap_profiler, s1), c"!FindHeapSnapshot(heap_profiler, s1)");
    let s2 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check_2!(s2, c"s2");
    check_eq!(1, HeapProfiler::get_snapshot_count(heap_profiler), c"1 == heap_profiler->GetSnapshotCount()");
    check!(find_heap_snapshot(heap_profiler, s2), c"FindHeapSnapshot(heap_profiler, s2)");
    let s3 = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check_2!(s3, c"s3");
    check_eq!(2, HeapProfiler::get_snapshot_count(heap_profiler), c"2 == heap_profiler->GetSnapshotCount()");
    let _cmp = cmp_ne_impl_lhs_heap_snapshot(s2, s3);
    rt::check!(_cmp, v8_fatal, c"s2 != s3");
    check!(find_heap_snapshot(heap_profiler, s3), c"FindHeapSnapshot(heap_profiler, s3)");
    HeapSnapshot::delete(s2 as *mut HeapSnapshot);
    check_eq!(1, HeapProfiler::get_snapshot_count(heap_profiler), c"1 == heap_profiler->GetSnapshotCount()");
    check!(!find_heap_snapshot(heap_profiler, s2), c"!FindHeapSnapshot(heap_profiler, s2)");
    check!(find_heap_snapshot(heap_profiler, s3), c"FindHeapSnapshot(heap_profiler, s3)");
    HeapSnapshot::delete(s3 as *mut HeapSnapshot);
    check_eq!(0, HeapProfiler::get_snapshot_count(heap_profiler), c"0 == heap_profiler->GetSnapshotCount()");
    check!(!find_heap_snapshot(heap_profiler, s3), c"!FindHeapSnapshot(heap_profiler, s3)");
}

pub static REGISTER_TEST_DELETE_HEAP_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_heap_snapshot() {
    CcTest::construct(
        REGISTER_TEST_DELETE_HEAP_SNAPSHOT.p(),
        Some(test_delete_heap_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"DeleteHeapSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_HEAP_SNAPSHOT.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver {
    pub base: HeapProfilerContextNameResolver,
}

impl ContextNameResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: HeapProfilerContextNameResolver::new() };
        this.base.vptr = &raw const CONTEXT_NAME_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapProfilerContextNameResolver::destroy(this as *mut HeapProfilerContextNameResolver);
    }

    #[inline]
    pub unsafe fn get_name(this: *mut Self, context: Local<Context>) -> *const i8 { c"Native context name".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolverVtable {
    pub get_name: unsafe fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut ContextNameResolver),
    pub delete: unsafe fn(*mut ContextNameResolver),
}

pub static CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<ContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextNameResolverVtable {
            get_name: |p0, p1| unsafe { ContextNameResolver::get_name(p0, rt::same_bytes(p1)) },
            destroy: ContextNameResolver::destroy,
            delete: |p0| unsafe {
                ContextNameResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub unsafe fn test_context_name_simple() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"document = { URL:\"abcdefgh\" };".as_ptr());
    let mut name_resolver = ContextNameResolver::new();
    let snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        &raw mut name_resolver as *mut HeapProfilerContextNameResolver,
        true,
        false,
    );
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let native_context = get_native_context(snapshot);
    check_not_null!(native_context, c"(native_context) != nullptr");
    check_eq_2!(native_context);
    let global = get_global_object(snapshot, true);
    check_not_null!(global, c"(global) != nullptr");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"Object [JSGlobalObject] / Native context name".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), get_name(global), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"Object [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"global_proxy".as_ptr(),
    );
    check_not_null!(global_proxy, c"(global_proxy) != nullptr");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"Object [JSGlobalProxy] / Native context name".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), get_name(global_proxy), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"Object [JSGlobalProxy] / Native context name\") == std::string(GetName(global_proxy))"
    );
}

pub static REGISTER_TEST_CONTEXT_NAME_SIMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_name_simple() {
    CcTest::construct(
        REGISTER_TEST_CONTEXT_NAME_SIMPLE.p(),
        Some(test_context_name_simple),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ContextNameSimple".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_NAME_SIMPLE.p());
}

pub unsafe fn test_context_name() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_constructor = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::set_class_name(
        Local::<FunctionTemplate>::arrow(&raw const global_constructor),
        v8_str(c"MyGlobal".as_ptr()),
    );
    let global_template = ObjectTemplate::make(isolate, global_constructor);
    rt::object!(
        env = LocalContext::construct_with_isolate(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            global_template,
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"document = { URL:\"abcdefgh\" };".as_ptr());
    let mut name_resolver = ContextNameResolver::new();
    let snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        &raw mut name_resolver as *mut HeapProfilerContextNameResolver,
        true,
        false,
    );
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let native_context = get_native_context(snapshot);
    check_not_null!(native_context, c"(native_context) != nullptr");
    check_eq_2!(native_context);
    let global = get_global_object(snapshot, false);
    check_not_null!(global, c"(global) != nullptr");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MyGlobal [JSGlobalObject] / Native context name".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), get_name(global), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"MyGlobal [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"global_proxy".as_ptr(),
    );
    check_not_null!(global_proxy, c"(global_proxy) != nullptr");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MyGlobal [JSGlobalProxy] / Native context name".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), get_name(global_proxy), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"MyGlobal [JSGlobalProxy] / Native context name\") == std::string(GetName(global_proxy))"
    );
}

pub static REGISTER_TEST_CONTEXT_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_name() {
    CcTest::construct(
        REGISTER_TEST_CONTEXT_NAME.p(),
        Some(test_context_name),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ContextName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_NAME.p());
}

pub unsafe fn test_context_name_detached() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_constructor = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::set_class_name(
        Local::<FunctionTemplate>::arrow(&raw const global_constructor),
        v8_str(c"MyGlobal".as_ptr()),
    );
    let global_template = ObjectTemplate::make(isolate, global_constructor);
    rt::object!(
        env = LocalContext::construct_with_isolate(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            global_template,
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"document = { URL:\"abcdefgh\" };".as_ptr());
    Context::detach_global(LocalContext::arrow(env));
    let mut name_resolver = ContextNameResolver::new();
    let snapshot = HeapProfiler::take_heap_snapshot_activity_control(
        heap_profiler,
        std::ptr::null_mut::<ActivityControl>(),
        &raw mut name_resolver as *mut HeapProfilerContextNameResolver,
        true,
        false,
    );
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let native_context = get_native_context(snapshot);
    check_not_null!(native_context, c"(native_context) != nullptr");
    check_eq_2!(native_context);
    let global = get_global_object(snapshot, false);
    check_not_null!(global, c"(global) != nullptr");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MyGlobal [JSGlobalObject] / Native context name".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), get_name(global), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"MyGlobal [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"global_proxy".as_ptr(),
    );
    check_not_null!(global_proxy, c"(global_proxy) != nullptr");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"Object [JSGlobalProxy] / <detached>".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), get_name(global_proxy), rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"Object [JSGlobalProxy] / <detached>\") == std::string(GetName(global_proxy))"
    );
}

pub static REGISTER_TEST_CONTEXT_NAME_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_name_detached() {
    CcTest::construct(
        REGISTER_TEST_CONTEXT_NAME_DETACHED.p(),
        Some(test_context_name_detached),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ContextNameDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_NAME_DETACHED.p());
}

pub unsafe fn test_global_object_fields() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"obj = {};".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_proxy = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"global_proxy".as_ptr(),
    );
    check_2!(global_proxy, c"global_proxy");
}

pub static REGISTER_TEST_GLOBAL_OBJECT_FIELDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_fields() {
    CcTest::construct(
        REGISTER_TEST_GLOBAL_OBJECT_FIELDS.p(),
        Some(test_global_object_fields),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GlobalObjectFields".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_FIELDS.p());
}

pub unsafe fn test_no_handle_leaks() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"document = { URL:\"abcdefgh\" };".as_ptr());
    let isolate = CcTest::i_isolate();
    let count_before = handles::HandleScope::number_of_handles(isolate);
    HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    let count_after = handles::HandleScope::number_of_handles(isolate);
    check_eq!(count_before, count_after, c"count_before == count_after");
}

pub static REGISTER_TEST_NO_HANDLE_LEAKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_handle_leaks() {
    CcTest::construct(
        REGISTER_TEST_NO_HANDLE_LEAKS.p(),
        Some(test_no_handle_leaks),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NoHandleLeaks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_HANDLE_LEAKS.p());
}

pub unsafe fn test_nodes_iteration() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    // Verify that we can find this object by iteration.
    let nodes_count = HeapSnapshot::get_nodes_count(snapshot);
    let mut count: i32 = 0;
    for i in 0..nodes_count {
        if HeapSnapshot::get_node(snapshot, i) == global {
            count = count.wrapping_add(1);
        }
    }
    check_eq!(1, count, c"1 == count");
}

pub static REGISTER_TEST_NODES_ITERATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_nodes_iteration() {
    CcTest::construct(
        REGISTER_TEST_NODES_ITERATION.p(),
        Some(test_nodes_iteration),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NodesIteration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NODES_ITERATION.p());
}

pub unsafe fn test_get_heap_value_for_node() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"a = { s_prop: 'value', n_prop: 'value2' };".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check!(
        Value::is_object(Local::<Value>::arrow(&HeapProfiler::find_object_by_id(
            heap_profiler,
            HeapGraphNode::get_id(global)
        ))),
        c"heap_profiler->FindObjectById(global->GetId())->IsObject()"
    );
    let js_global = get_hidden_prototype(LocalContext::isolate(env), Context::global(LocalContext::arrow(env)));
    let _cmp = cmp_eq_impl_local::<Object, Value>(
        &raw const js_global,
        &HeapProfiler::find_object_by_id(heap_profiler, HeapGraphNode::get_id(global)),
    );
    rt::check!(_cmp, v8_fatal, c"js_global == heap_profiler->FindObjectById(global->GetId())");
    let obj = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    check!(
        Value::is_object(Local::<Value>::arrow(&HeapProfiler::find_object_by_id(
            heap_profiler,
            HeapGraphNode::get_id(obj)
        ))),
        c"heap_profiler->FindObjectById(obj->GetId())->IsObject()"
    );
    let js_obj = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"a".as_ptr())),
    ))
    .as_();
    let _cmp = cmp_eq_impl_local::<Object, Value>(
        &raw const js_obj,
        &HeapProfiler::find_object_by_id(heap_profiler, HeapGraphNode::get_id(obj)),
    );
    rt::check!(_cmp, v8_fatal, c"js_obj == heap_profiler->FindObjectById(obj->GetId())");
    let s_prop =
        get_property(LocalContext::isolate(env), obj, v8_profiler::HeapGraphEdgeType::Property, c"s_prop".as_ptr());
    let js_s_prop = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_obj),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"s_prop".as_ptr())),
    ))
    .as_string();
    let _cmp = cmp_eq_impl_local::<String, Value>(
        &raw const js_s_prop,
        &HeapProfiler::find_object_by_id(heap_profiler, HeapGraphNode::get_id(s_prop)),
    );
    rt::check!(_cmp, v8_fatal, c"js_s_prop == heap_profiler->FindObjectById(s_prop->GetId())");
    let n_prop =
        get_property(LocalContext::isolate(env), obj, v8_profiler::HeapGraphEdgeType::Property, c"n_prop".as_ptr());
    let js_n_prop = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_obj),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"n_prop".as_ptr())),
    ))
    .as_string();
    let _cmp = cmp_eq_impl_local::<String, Value>(
        &raw const js_n_prop,
        &HeapProfiler::find_object_by_id(heap_profiler, HeapGraphNode::get_id(n_prop)),
    );
    rt::check!(_cmp, v8_fatal, c"js_n_prop == heap_profiler->FindObjectById(n_prop->GetId())");
}

pub static REGISTER_TEST_GET_HEAP_VALUE_FOR_NODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_heap_value_for_node() {
    CcTest::construct(
        REGISTER_TEST_GET_HEAP_VALUE_FOR_NODE.p(),
        Some(test_get_heap_value_for_node),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetHeapValueForNode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_HEAP_VALUE_FOR_NODE.p());
}

pub unsafe fn test_get_heap_value_for_deleted_object() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // It is impossible to delete a global property, so we are about to delete a
    // property of the "a" object. Also, the "p" object can't be an empty one
    // because the empty object is static and isn't actually deleted.
    compile_run_str(c"a = { p: { r: {} } };".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let obj = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"a".as_ptr());
    let prop = get_property(LocalContext::isolate(env), obj, v8_profiler::HeapGraphEdgeType::Property, c"p".as_ptr());
    {
        // Perform the check inside a nested local scope to avoid creating a
        // reference to the object we are deleting.
        let _inner_scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        check!(
            Value::is_object(Local::<Value>::arrow(&HeapProfiler::find_object_by_id(
                heap_profiler,
                HeapGraphNode::get_id(prop)
            ))),
            c"heap_profiler->FindObjectById(prop->GetId())->IsObject()"
        );
    }
    compile_run_str(c"delete a.p;".as_ptr());
    {
        // Exclude the stack during object finding, so that conservative stack
        // scanning may not accidentally mark the object as reachable.
        let heap = isolate::Isolate::heap(LocalContext::isolate(env) as *mut isolate::Isolate);
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        check!(
            HeapProfiler::find_object_by_id(heap_profiler, HeapGraphNode::get_id(prop)).base.base.is_empty(),
            c"heap_profiler->FindObjectById(prop->GetId()).IsEmpty()"
        );
    }
}

pub static REGISTER_TEST_GET_HEAP_VALUE_FOR_DELETED_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_heap_value_for_deleted_object() {
    CcTest::construct(
        REGISTER_TEST_GET_HEAP_VALUE_FOR_DELETED_OBJECT.p(),
        Some(test_get_heap_value_for_deleted_object),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetHeapValueForDeletedObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_HEAP_VALUE_FOR_DELETED_OBJECT.p());
}

pub unsafe fn string_cmp(ref_: *const i8, act: Tagged<string::String>) -> i32 {
    rt::scoped!(UniquePtrI8Array, s_act = string::String::to_c_string(act.arrow(), std::ptr::null_mut::<usize>()));
    let result = strcmp(ref_, s_act.get());
    if result != 0 {
        rt::fprintf(*stderr.p(), c"Expected: \"%s\", Actual: \"%s\"\n".as_ptr(), rt::va!(ref_, s_act.get()));
    }
    result
}

pub unsafe fn test_get_constructor() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let i_isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    compile_run_str(c"function Constructor1() {};\nvar obj1 = new Constructor1();\nvar Constructor2 = function() {};\nvar obj2 = new Constructor2();\nvar obj3 = {};\nobj3.__proto__ = { constructor: function Constructor3() {} };\nvar obj4 = {};\n// Slow properties\nfor (var i=0; i<2000; ++i) obj4[\"p\" + i] = i;\nobj4.__proto__ = { constructor: function Constructor4() {} };\nvar obj5 = {};\nvar obj6 = {};\nobj6.constructor = 6;".as_ptr());
    let js_global = get_hidden_prototype(LocalContext::isolate(env), Context::global(LocalContext::arrow(env)));
    let obj1 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj1".as_ptr())),
    ))
    .as_();
    let js_obj1 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj1)),
    );
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj1.deref()))
            .base
            .is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj1).is_null()"
    );
    let obj2 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj2".as_ptr())),
    ))
    .as_();
    let js_obj2 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj2)),
    );
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj2.deref()))
            .base
            .is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj2).is_null()"
    );
    let obj3 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj3".as_ptr())),
    ))
    .as_();
    let js_obj3 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj3)),
    );
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj3.deref()))
            .base
            .is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj3).is_null()"
    );
    let obj4 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj4".as_ptr())),
    ))
    .as_();
    let js_obj4 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj4)),
    );
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj4.deref()))
            .base
            .is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj4).is_null()"
    );
    let obj5 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj5".as_ptr())),
    ))
    .as_();
    let js_obj5 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj5)),
    );
    check!(
        V8HeapExplorer::get_constructor(i_isolate, <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj5.deref()))
            .base
            .is_null(),
        c"i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj5).is_null()"
    );
    let obj6 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj6".as_ptr())),
    ))
    .as_();
    let js_obj6 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj6)),
    );
    check!(
        V8HeapExplorer::get_constructor(i_isolate, <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj6.deref()))
            .base
            .is_null(),
        c"i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj6).is_null()"
    );
}

pub static REGISTER_TEST_GET_CONSTRUCTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_constructor() {
    CcTest::construct(
        REGISTER_TEST_GET_CONSTRUCTOR.p(),
        Some(test_get_constructor),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetConstructor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_CONSTRUCTOR.p());
}

pub unsafe fn test_get_constructor_name() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let i_isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    compile_run_str(c"function Constructor1() {};\nvar obj1 = new Constructor1();\nvar Constructor2 = function() {};\nvar obj2 = new Constructor2();\nvar obj3 = {};\nobj3.__proto__ = { constructor: function Constructor3() {} };\nvar obj4 = {};\n// Slow properties\nfor (var i=0; i<2000; ++i) obj4[\"p\" + i] = i;\nobj4.__proto__ = { constructor: function Constructor4() {} };\nvar obj5 = {};\nvar obj6 = {};\nobj6.constructor = 6;".as_ptr());
    let js_global = get_hidden_prototype(LocalContext::isolate(env), Context::global(LocalContext::arrow(env)));
    let obj1 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj1".as_ptr())),
    ))
    .as_();
    let js_obj1 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj1)),
    );
    check_eq!(
        0,
        string_cmp(c"Constructor1".as_ptr(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj1.deref())),
        c"0 == StringCmp(\"Constructor1\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj1))"
    );
    let obj2 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj2".as_ptr())),
    ))
    .as_();
    let js_obj2 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj2)),
    );
    check_eq!(
        0,
        string_cmp(c"Constructor2".as_ptr(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj2.deref())),
        c"0 == StringCmp(\"Constructor2\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj2))"
    );
    let obj3 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj3".as_ptr())),
    ))
    .as_();
    let js_obj3 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj3)),
    );
    check_eq!(
        0,
        string_cmp(c"Constructor3".as_ptr(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj3.deref())),
        c"0 == StringCmp(\"Constructor3\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj3))"
    );
    let obj4 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj4".as_ptr())),
    ))
    .as_();
    let js_obj4 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj4)),
    );
    check_eq!(
        0,
        string_cmp(c"Constructor4".as_ptr(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj4.deref())),
        c"0 == StringCmp(\"Constructor4\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj4))"
    );
    let obj5 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj5".as_ptr())),
    ))
    .as_();
    let js_obj5 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj5)),
    );
    check_eq!(
        0,
        string_cmp(c"Object".as_ptr(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj5.deref())),
        c"0 == StringCmp(\"Object\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj5))"
    );
    let obj6 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const js_global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj6".as_ptr())),
    ))
    .as_();
    let js_obj6 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj6)),
    );
    check_eq!(
        0,
        string_cmp(c"Object".as_ptr(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj6.deref())),
        c"0 == StringCmp(\"Object\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj6))"
    );
}

pub static REGISTER_TEST_GET_CONSTRUCTOR_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_constructor_name() {
    CcTest::construct(
        REGISTER_TEST_GET_CONSTRUCTOR_NAME.p(),
        Some(test_get_constructor_name),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"GetConstructorName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_CONSTRUCTOR_NAME.p());
}

pub unsafe fn test_fast_case_accessors() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"var obj1 = {};\nobj1.__defineGetter__('propWithGetter', function Y() {\n  return 42;\n});\nobj1.__defineSetter__('propWithSetter', function Z(value) {\n  return this.value_ = value;\n});\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let obj1 =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"obj1".as_ptr());
    check_2!(obj1, c"obj1");
    let mut func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"get propWithGetter".as_ptr(),
    );
    check_2!(func, c"func");
    func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"set propWithGetter".as_ptr(),
    );
    check!(func.is_null(), c"!func");
    func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"set propWithSetter".as_ptr(),
    );
    check_2!(func, c"func");
    func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"get propWithSetter".as_ptr(),
    );
    check!(func.is_null(), c"!func");
}

pub static REGISTER_TEST_FAST_CASE_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_case_accessors() {
    CcTest::construct(
        REGISTER_TEST_FAST_CASE_ACCESSORS.p(),
        Some(test_fast_case_accessors),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"FastCaseAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_CASE_ACCESSORS.p());
}

pub unsafe fn test_fast_case_redefined_accessors() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"var obj1 = {};\nObject.defineProperty(obj1, 'prop', {   get: function() { return 42; },\n  set: function(value) { return this.prop_ = value; },\n  configurable: true,\n  enumerable: true,\n});\nObject.defineProperty(obj1, 'prop', {   get: function() { return 153; },\n  set: function(value) { return this.prop_ = value; },\n  configurable: true,\n  enumerable: true,\n});\n".as_ptr());
    let js_global = get_hidden_prototype(LocalContext::isolate(env), Context::global(LocalContext::arrow(env)));
    Utils::open_handle_object(Local::<Object>::deref(
        &MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const js_global),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"obj1".as_ptr())),
        ))
        .as_(),
    ));
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let obj1 =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"obj1".as_ptr());
    check_2!(obj1, c"obj1");
    let mut func =
        get_property(LocalContext::isolate(env), obj1, v8_profiler::HeapGraphEdgeType::Property, c"get prop".as_ptr());
    check_2!(func, c"func");
    func =
        get_property(LocalContext::isolate(env), obj1, v8_profiler::HeapGraphEdgeType::Property, c"set prop".as_ptr());
    check_2!(func, c"func");
}

pub static REGISTER_TEST_FAST_CASE_REDEFINED_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_case_redefined_accessors() {
    CcTest::construct(
        REGISTER_TEST_FAST_CASE_REDEFINED_ACCESSORS.p(),
        Some(test_fast_case_redefined_accessors),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"FastCaseRedefinedAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_CASE_REDEFINED_ACCESSORS.p());
}

pub unsafe fn test_slow_case_accessors() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"var obj1 = {};\nfor (var i = 0; i < 100; ++i) obj1['z' + i] = {};obj1.__defineGetter__('propWithGetter', function Y() {\n  return 42;\n});\nobj1.__defineSetter__('propWithSetter', function Z(value) {\n  return this.value_ = value;\n});\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let obj1 =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"obj1".as_ptr());
    check_2!(obj1, c"obj1");
    let mut func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"get propWithGetter".as_ptr(),
    );
    check_2!(func, c"func");
    func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"set propWithGetter".as_ptr(),
    );
    check!(func.is_null(), c"!func");
    func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"set propWithSetter".as_ptr(),
    );
    check_2!(func, c"func");
    func = get_property(
        LocalContext::isolate(env),
        obj1,
        v8_profiler::HeapGraphEdgeType::Property,
        c"get propWithSetter".as_ptr(),
    );
    check!(func.is_null(), c"!func");
}

pub static REGISTER_TEST_SLOW_CASE_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_slow_case_accessors() {
    CcTest::construct(
        REGISTER_TEST_SLOW_CASE_ACCESSORS.p(),
        Some(test_slow_case_accessors),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SlowCaseAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SLOW_CASE_ACCESSORS.p());
}

pub unsafe fn test_hidden_properties_fast_case() {
    let isolate = CcTest::isolate();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    compile_run_str(c"function C(x) { this.a = this; this.b = x; }\nc = new C(2012);\n".as_ptr());
    let mut snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let mut global = get_global_object(snapshot, true);
    let mut c = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"c".as_ptr());
    check_2!(c, c"c");
    let mut hidden_props = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"<symbol key>".as_ptr());
    check!(hidden_props.is_null(), c"!hidden_props");
    let c_handle = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"c".as_ptr())),
    ));
    check!(
        !c_handle.base.base.is_empty() && Value::is_object(Local::<Value>::arrow(&raw const c_handle)),
        c"!cHandle.IsEmpty() && cHandle->IsObject()"
    );
    Maybe::<bool>::from_just_mut(&mut Object::set_private(
        Local::<Object>::arrow(&MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(
            Local::<Value>::arrow(&raw const c_handle),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
        Private::for_api(LocalContext::isolate(env), v8_str(c"key".as_ptr())),
        Local::<Value>::from_local(v8_str(c"val".as_ptr())),
    ));
    snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    global = get_global_object(snapshot, true);
    c = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"c".as_ptr());
    check_2!(c, c"c");
    hidden_props = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"<symbol key>".as_ptr());
    check_2!(hidden_props, c"hidden_props");
}

pub static REGISTER_TEST_HIDDEN_PROPERTIES_FAST_CASE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_hidden_properties_fast_case() {
    CcTest::construct(
        REGISTER_TEST_HIDDEN_PROPERTIES_FAST_CASE.p(),
        Some(test_hidden_properties_fast_case),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HiddenPropertiesFastCase".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HIDDEN_PROPERTIES_FAST_CASE.p());
}

pub unsafe fn test_symbols_and_private_class_fields() {
    let isolate = CcTest::isolate();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    compile_run_str(c"class C { #private = this; [Symbol('MySymbol')] = this; };\nc = new C;\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let c = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"c".as_ptr());
    check_2!(c, c"c");
    let mut prop = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"#private".as_ptr());
    check_2!(prop, c"prop");
    prop = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"<symbol MySymbol>".as_ptr());
    check_2!(prop, c"prop");
}

pub static REGISTER_TEST_SYMBOLS_AND_PRIVATE_CLASS_FIELDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_symbols_and_private_class_fields() {
    CcTest::construct(
        REGISTER_TEST_SYMBOLS_AND_PRIVATE_CLASS_FIELDS.p(),
        Some(test_symbols_and_private_class_fields),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SymbolsAndPrivateClassFields".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SYMBOLS_AND_PRIVATE_CLASS_FIELDS.p());
}

pub unsafe fn test_accessor_info() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function foo(x) { }\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let foo =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"foo".as_ptr());
    check_2!(foo, c"foo");
    let map = get_property(LocalContext::isolate(env), foo, v8_profiler::HeapGraphEdgeType::Internal, c"map".as_ptr());
    check_2!(map, c"map");
    let descriptors = get_property(
        LocalContext::isolate(env),
        map,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"descriptors".as_ptr(),
    );
    check_2!(descriptors, c"descriptors");
    let length_name =
        get_property(LocalContext::isolate(env), descriptors, v8_profiler::HeapGraphEdgeType::Internal, c"0".as_ptr());
    check_2!(length_name, c"length_name");
    check_eq_2!(
        t,
        0,
        strcmp(
            c"length".as_ptr(),
            Utf8Value::deref({
                Utf8Value::construct(
                    t.p(),
                    LocalContext::isolate(env),
                    Local::<Value>::from_local(HeapGraphNode::get_name(length_name)),
                );
                t.live()
            })
        ),
        c"0 == strcmp(\"length\", *v8::String::Utf8Value(env.isolate(), length_name->GetName()))"
    );
    let length_accessor =
        get_property(LocalContext::isolate(env), descriptors, v8_profiler::HeapGraphEdgeType::Internal, c"2".as_ptr());
    check_2!(length_accessor, c"length_accessor");
    check_eq_2!(
        t,
        0,
        strcmp(
            c"system / AccessorInfo".as_ptr(),
            Utf8Value::deref({
                Utf8Value::construct(
                    t.p(),
                    LocalContext::isolate(env),
                    Local::<Value>::from_local(HeapGraphNode::get_name(length_accessor)),
                );
                t.live()
            })
        ),
        c"0 == strcmp(\"system / AccessorInfo\", *v8::String::Utf8Value(env.isolate(), length_accessor->GetName()))"
    );
    let name = get_property(
        LocalContext::isolate(env),
        length_accessor,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"name".as_ptr(),
    );
    check_2!(name, c"name");
}

pub static REGISTER_TEST_ACCESSOR_INFO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_accessor_info() {
    CcTest::construct(
        REGISTER_TEST_ACCESSOR_INFO.p(),
        Some(test_accessor_info),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AccessorInfo".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ACCESSOR_INFO.p());
}

pub unsafe fn test_js_generator_object() {
    let isolate = CcTest::isolate();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    compile_run_str(c"function* foo() { yield 1; }\ng = foo();\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let g = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"g".as_ptr());
    check_2!(g, c"g");
    let function =
        get_property(LocalContext::isolate(env), g, v8_profiler::HeapGraphEdgeType::Internal, c"function".as_ptr());
    check_2!(function, c"function");
    let context =
        get_property(LocalContext::isolate(env), g, v8_profiler::HeapGraphEdgeType::Internal, c"context".as_ptr());
    check_2!(context, c"context");
    let receiver =
        get_property(LocalContext::isolate(env), g, v8_profiler::HeapGraphEdgeType::Internal, c"receiver".as_ptr());
    check_2!(receiver, c"receiver");
    let parameters_and_registers = get_property(
        LocalContext::isolate(env),
        g,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"parameters_and_registers".as_ptr(),
    );
    check_2!(parameters_and_registers, c"parameters_and_registers");
    let continuation =
        get_property(LocalContext::isolate(env), g, v8_profiler::HeapGraphEdgeType::Internal, c"continuation".as_ptr());
    check_2!(continuation, c"continuation");
}

pub static REGISTER_TEST_JS_GENERATOR_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_generator_object() {
    CcTest::construct(
        REGISTER_TEST_JS_GENERATOR_OBJECT.p(),
        Some(test_js_generator_object),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"JSGeneratorObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_GENERATOR_OBJECT.p());
}

pub unsafe fn has_weak_edge(node: *const HeapGraphNode) -> bool {
    let mut i: i32 = 0;
    while i < HeapGraphNode::get_children_count(node) {
        let handle_edge = HeapGraphNode::get_child(node, i);
        if matches!(v8_profiler::HeapGraphEdge::get_type(handle_edge), v8_profiler::HeapGraphEdgeType::Weak) {
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn has_weak_global_handle() -> bool {
    let isolate = CcTest::isolate();
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let gc_roots = get_node(HeapSnapshot::get_root(snapshot), HeapGraphNodeType::Synthetic, c"(GC roots)".as_ptr());
    check_2!(gc_roots, c"gc_roots");
    let global_handles = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"(Global handles)".as_ptr());
    check_2!(global_handles, c"global_handles");
    has_weak_edge(global_handles)
}

pub unsafe fn test_weak_global_handle() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    check!(!has_weak_global_handle(), c"!HasWeakGlobalHandle()");
    rt::scoped!(Global<Object>, handle = Global::<Object>::new());
    PersistentBase::<Object>::reset_with_isolate(
        &raw mut handle.base,
        LocalContext::isolate(env),
        &Object::make(LocalContext::isolate(env)),
    );
    PersistentBase::<Object>::set_weak(&raw mut handle.base);
    check!(has_weak_global_handle(), c"HasWeakGlobalHandle()");
}

pub static REGISTER_TEST_WEAK_GLOBAL_HANDLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_weak_global_handle() {
    CcTest::construct(
        REGISTER_TEST_WEAK_GLOBAL_HANDLE.p(),
        Some(test_weak_global_handle),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"WeakGlobalHandle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WEAK_GLOBAL_HANDLE.p());
}

pub unsafe fn test_sfi_and_js_function_weak_refs() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"fun = (function (x) { return function () { return x + 1; } })(1);".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let fun =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"fun".as_ptr());
    check!(!has_weak_edge(fun), c"!HasWeakEdge(fun)");
    let shared =
        get_property(LocalContext::isolate(env), fun, v8_profiler::HeapGraphEdgeType::Internal, c"shared".as_ptr());
    check!(!has_weak_edge(shared), c"!HasWeakEdge(shared)");
}

pub static REGISTER_TEST_SFI_AND_JS_FUNCTION_WEAK_REFS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sfi_and_js_function_weak_refs() {
    CcTest::construct(
        REGISTER_TEST_SFI_AND_JS_FUNCTION_WEAK_REFS.p(),
        Some(test_sfi_and_js_function_weak_refs),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SfiAndJsFunctionWeakRefs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SFI_AND_JS_FUNCTION_WEAK_REFS.p());
}

pub unsafe fn test_all_strong_gc_roots_have_names() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"foo = {};".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let gc_roots = get_node(HeapSnapshot::get_root(snapshot), HeapGraphNodeType::Synthetic, c"(GC roots)".as_ptr());
    check_2!(gc_roots, c"gc_roots");
    let strong_roots = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"(Strong roots)".as_ptr());
    check_2!(strong_roots, c"strong_roots");
    let mut i: i32 = 0;
    while i < HeapGraphNode::get_children_count(strong_roots) {
        {
            let edge = HeapGraphNode::get_child(strong_roots, i);
            let _cmp = cmp_eq_impl_heap_graph_edge_type(
                v8_profiler::HeapGraphEdgeType::Internal,
                v8_profiler::HeapGraphEdge::get_type(edge),
            );
            rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == edge->GetType()");
            rt::object!(
                name = Utf8Value::construct(LocalContext::isolate(env), v8_profiler::HeapGraphEdge::get_name(edge))
            );
            check_4!(isalpha(*Utf8Value::deref(name) as i32), c"isalpha(**name)");
        }
        i += 1;
    }
}

pub static REGISTER_TEST_ALL_STRONG_GC_ROOTS_HAVE_NAMES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_all_strong_gc_roots_have_names() {
    CcTest::construct(
        REGISTER_TEST_ALL_STRONG_GC_ROOTS_HAVE_NAMES.p(),
        Some(test_all_strong_gc_roots_have_names),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AllStrongGcRootsHaveNames".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALL_STRONG_GC_ROOTS_HAVE_NAMES.p());
}

pub unsafe fn test_no_refs_to_non_essential_entries() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"global_object = {};\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_object = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"global_object".as_ptr(),
    );
    check_2!(global_object, c"global_object");
    let properties = get_property(
        LocalContext::isolate(env),
        global_object,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"properties".as_ptr(),
    );
    check!(properties.is_null(), c"!properties");
    let elements = get_property(
        LocalContext::isolate(env),
        global_object,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"elements".as_ptr(),
    );
    check!(elements.is_null(), c"!elements");
}

pub static REGISTER_TEST_NO_REFS_TO_NON_ESSENTIAL_ENTRIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_refs_to_non_essential_entries() {
    CcTest::construct(
        REGISTER_TEST_NO_REFS_TO_NON_ESSENTIAL_ENTRIES.p(),
        Some(test_no_refs_to_non_essential_entries),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"NoRefsToNonEssentialEntries".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_REFS_TO_NON_ESSENTIAL_ENTRIES.p());
}

pub unsafe fn test_map_has_descriptors_and_transitions() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"obj = { a: 10 };\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_object =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"obj".as_ptr());
    check_2!(global_object, c"global_object");
    let map = get_property(
        LocalContext::isolate(env),
        global_object,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"map".as_ptr(),
    );
    check_2!(map, c"map");
    let own_descriptors = get_property(
        LocalContext::isolate(env),
        map,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"descriptors".as_ptr(),
    );
    check_2!(own_descriptors, c"own_descriptors");
    let own_transitions = get_property(
        LocalContext::isolate(env),
        map,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"transitions".as_ptr(),
    );
    check!(own_transitions.is_null(), c"!own_transitions");
}

pub static REGISTER_TEST_MAP_HAS_DESCRIPTORS_AND_TRANSITIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_map_has_descriptors_and_transitions() {
    CcTest::construct(
        REGISTER_TEST_MAP_HAS_DESCRIPTORS_AND_TRANSITIONS.p(),
        Some(test_map_has_descriptors_and_transitions),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"MapHasDescriptorsAndTransitions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MAP_HAS_DESCRIPTORS_AND_TRANSITIONS.p());
}

pub unsafe fn test_many_locals_in_shared_context() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let num_objects: i32 = 6000;
    compile_run_str(c"var n = 6000;var result = [];result.push('(function outer() {');for (var i = 0; i < n; i++) {    var f = 'function f_' + i + '() { ';    if (i > 0)        f += 'f_' + (i - 1) + '();';    f += ' }';    result.push(f);}result.push('return f_' + (n - 1) + ';');result.push('})()');var ok = eval(result.join('\\n'));".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let ok_object =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"ok".as_ptr());
    check_2!(ok_object, c"ok_object");
    let context_object = get_property(
        LocalContext::isolate(env),
        ok_object,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"context".as_ptr(),
    );
    check_2!(context_object, c"context_object");
    // Check the objects are not duplicated in the context.
    check_eq!(
        ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 + num_objects - 1,
        HeapGraphNode::get_children_count(context_object),
        c"i::Context::MIN_CONTEXT_EXTENDED_SLOTS + num_objects - 1 == context_object->GetChildrenCount()"
    );
    // Check all the objects have got their names.
    // ... well check just every 15th because otherwise it's too slow in debug.
    let mut i: i32 = 0;
    while i < num_objects - 1 {
        {
            rt::local!(var_name, array<i8, 100>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 100>, 100>(var_name), c"f_%d".as_ptr(), rt::va!(i));
            let f_object = get_property(
                LocalContext::isolate(env),
                context_object,
                v8_profiler::HeapGraphEdgeType::ContextVariable,
                array::<i8, 100>::data(var_name),
            );
            check_2!(f_object, c"f_object");
        }
        i += 15;
    }
}

pub static REGISTER_TEST_MANY_LOCALS_IN_SHARED_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_many_locals_in_shared_context() {
    CcTest::construct(
        REGISTER_TEST_MANY_LOCALS_IN_SHARED_CONTEXT.p(),
        Some(test_many_locals_in_shared_context),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ManyLocalsInSharedContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MANY_LOCALS_IN_SHARED_CONTEXT.p());
}

pub unsafe fn test_allocation_sites_are_visible() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    compile_run_str(c"fun = function () { var a = [3, 2, 1]; return a; }\nfun();".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let fun_code =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"fun".as_ptr());
    check_2!(fun_code, c"fun_code");
    let feedback_cell = get_property(
        LocalContext::isolate(env),
        fun_code,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"feedback_cell".as_ptr(),
    );
    check_2!(feedback_cell, c"feedback_cell");
    let vector = get_property(
        LocalContext::isolate(env),
        feedback_cell,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"value".as_ptr(),
    );
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Code, HeapGraphNode::get_type(vector));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kCode == vector->GetType()");
    check_eq!(5, HeapGraphNode::get_children_count(vector), c"5 == vector->GetChildrenCount()");
    // The last value in the feedback vector should be the boilerplate,
    // found in AllocationSite.transition_info.
    let prop = HeapGraphNode::get_child(vector, 4);
    let allocation_site = v8_profiler::HeapGraphEdge::get_to_node(prop);
    rt::object!(
        name = Utf8Value::construct(
            LocalContext::isolate(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(allocation_site))
        )
    );
    check_eq!(
        0,
        strcmp(c"system / AllocationSite".as_ptr(), Utf8Value::deref(name)),
        c"0 == strcmp(\"system / AllocationSite\", *name)"
    );
    let transition_info = get_property(
        LocalContext::isolate(env),
        allocation_site,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"transition_info".as_ptr(),
    );
    check_2!(transition_info, c"transition_info");
    let elements = get_property(
        LocalContext::isolate(env),
        transition_info,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"elements".as_ptr(),
    );
    check_2!(elements, c"elements");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::Code, HeapGraphNode::get_type(elements));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kCode == elements->GetType()");
    check_eq!(
        <TaggedArrayBase<fixed_array::FixedArray, objects::Object>>::size_for(3),
        HeapGraphNode::get_shallow_size(elements) as i32,
        c"i::FixedArray::SizeFor(3) == static_cast<int>(elements->GetShallowSize())"
    );
    let array_val = HeapProfiler::find_object_by_id(heap_profiler, HeapGraphNode::get_id(transition_info));
    check!(Value::is_array(Local::<Value>::arrow(&raw const array_val)), c"array_val->IsArray()");
    let array = Local::<Array>::cast(array_val);
    // Verify the array is "a" in the code above.
    check_eq_2!(3, Array::length(Local::<Array>::arrow(&raw const array)), c"3u == array->Length()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Integer>::arrow(&Integer::make(isolate, 3)) as *const Value, LocalContext::local(env), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const array) as *mut Object, LocalContext::local(env), Local::<Value>::from_local_integer(Integer::make(isolate, 0)))))), c"v8::Integer::New(isolate, 3) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 0)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Integer>::arrow(&Integer::make(isolate, 2)) as *const Value, LocalContext::local(env), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const array) as *mut Object, LocalContext::local(env), Local::<Value>::from_local_integer(Integer::make(isolate, 1)))))), c"v8::Integer::New(isolate, 2) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 1)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Integer>::arrow(&Integer::make(isolate, 1)) as *const Value, LocalContext::local(env), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const array) as *mut Object, LocalContext::local(env), Local::<Value>::from_local_integer(Integer::make(isolate, 2)))))), c"v8::Integer::New(isolate, 1) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 2)) .ToLocalChecked()) .FromJust()");
}

pub static REGISTER_TEST_ALLOCATION_SITES_ARE_VISIBLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocation_sites_are_visible() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATION_SITES_ARE_VISIBLE.p(),
        Some(test_allocation_sites_are_visible),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AllocationSitesAreVisible".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATION_SITES_ARE_VISIBLE.p());
}

pub unsafe fn test_js_function_has_code_link() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function foo(x, y) { return x + y; }\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let foo_func =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"foo".as_ptr());
    check_2!(foo_func, c"foo_func");
    let code =
        get_property(LocalContext::isolate(env), foo_func, v8_profiler::HeapGraphEdgeType::Internal, c"code".as_ptr());
    check_2!(code, c"code");
}

pub static REGISTER_TEST_JS_FUNCTION_HAS_CODE_LINK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_function_has_code_link() {
    CcTest::construct(
        REGISTER_TEST_JS_FUNCTION_HAS_CODE_LINK.p(),
        Some(test_js_function_has_code_link),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"JSFunctionHasCodeLink".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_FUNCTION_HAS_CODE_LINK.p());
}

pub unsafe fn get_node_by_path(
    isolate: *mut Isolate,
    snapshot: *const HeapSnapshot,
    path: *mut *const i8,
    depth: i32,
) -> *const HeapGraphNode {
    let mut node = HeapSnapshot::get_root(snapshot);
    for current_depth in 0..depth {
        let count = HeapGraphNode::get_children_count(node);
        let mut i: i32 = 0;
        while i < count {
            {
                let edge = HeapGraphNode::get_child(node, i);
                let to_node = v8_profiler::HeapGraphEdge::get_to_node(edge);
                rt::object!(edge_name = Utf8Value::construct(isolate, v8_profiler::HeapGraphEdge::get_name(edge)));
                rt::object!(
                    node_name =
                        Utf8Value::construct(isolate, Local::<Value>::from_local(HeapGraphNode::get_name(to_node)))
                );
                rt::local!(name, array<i8, 100>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 100>, 100>(name),
                    c"%s::%s".as_ptr(),
                    rt::va!(Utf8Value::deref(edge_name), Utf8Value::deref(node_name)),
                );
                if !strstr(array::<i8, 100>::data(name), *path.offset(current_depth as isize)).is_null() {
                    node = to_node;
                    break;
                }
            }
            i += 1;
        }
        if i == count {
            return std::ptr::null::<HeapGraphNode>();
        }
    }
    node
}

pub unsafe fn test_check_code_names() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"var a = 1.1;".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let mut builtin_path1: [*const i8; 3] = [
        c"::(GC roots)".as_ptr(),
        c"::(Builtins)".as_ptr(),
        c"::system / Code / KeyedLoadIC_PolymorphicName (builtin)".as_ptr(),
    ];
    let mut node = get_node_by_path(
        LocalContext::isolate(env),
        snapshot,
        &raw mut builtin_path1 as *mut *const i8,
        arraysize_2!(builtin_path1),
    );
    check_2!(node, c"node");
    let mut builtin_path2: [*const i8; 3] =
        [c"::(GC roots)".as_ptr(), c"::(Builtins)".as_ptr(), c"::system / Code / CompileLazy (builtin)".as_ptr()];
    node = get_node_by_path(
        LocalContext::isolate(env),
        snapshot,
        &raw mut builtin_path2 as *mut *const i8,
        arraysize_2!(builtin_path2),
    );
    check_2!(node, c"node");
    rt::object!(
        node_name =
            Utf8Value::construct(LocalContext::isolate(env), Local::<Value>::from_local(HeapGraphNode::get_name(node)))
    );
    check_eq!(
        0,
        strcmp(c"system / Code / CompileLazy (builtin)".as_ptr(), Utf8Value::deref(node_name)),
        c"0 == strcmp(\"system / Code / CompileLazy (builtin)\", *node_name)"
    );
}

pub static REGISTER_TEST_CHECK_CODE_NAMES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_check_code_names() {
    CcTest::construct(
        REGISTER_TEST_CHECK_CODE_NAMES.p(),
        Some(test_check_code_names),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"CheckCodeNames".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CHECK_CODE_NAMES.p());
}

pub static RECORD_TRACE_TREE_SOURCE: rt::Global<*const i8> = rt::Global::new(c"var topFunctions = [];\nvar global = this;\nfunction generateFunctions(width, depth) {\n  var script = [];\n  for (var i = 0; i < width; i++) {\n    for (var j = 0; j < depth; j++) {\n      script.push('function f_' + i + '_' + j + '(x) {\\n');\n      script.push('  try {\\n');\n      if (j < depth-2) {\n        script.push('    return f_' + i + '_' + (j+1) + '(x+1);\\n');\n      } else if (j == depth - 2) {\n        script.push('    return new f_' + i + '_' + (depth - 1) + '();\\n');\n      } else if (j == depth - 1) {\n        script.push('    this.ts = Date.now();\\n');\n      }\n      script.push('  } catch (e) {}\\n');\n      script.push('}\\n');\n      \n    }\n  }\n  var script = script.join('');\n  // throw script;\n  global.eval(script);\n  for (var i = 0; i < width; i++) {\n    topFunctions.push(this['f_' + i + '_0']);\n  }\n}\n\nvar width = 3;\nvar depth = 3;\ngenerateFunctions(width, depth);\nvar instances = [];\nfunction start() {\n  for (var i = 0; i < width; i++) {\n    instances.push(topFunctions[i](0));\n  }\n}\n\nfor (var i = 0; i < 100; i++) start();\n".as_ptr());

pub unsafe fn find_node(tracker: *mut AllocationTracker, names: Vector<*const i8>) -> *mut AllocationTraceNode {
    let mut node = AllocationTraceTree::root(AllocationTracker::trace_tree(tracker));
    let mut i: i32 = 0;
    while !node.is_null() && i < names.length() {
        let name = *names.index(i as usize);
        let children = AllocationTraceNode::children(node);
        node = std::ptr::null_mut::<AllocationTraceNode>();
        for child in rt::values(
            VectorAllocationTraceNode::begin_const(children).__i,
            VectorAllocationTraceNode::end_const(children).__i,
        ) {
            let index = AllocationTraceNode::function_info_index(child);
            let info = *VectorFunctionInfo::index_const(AllocationTracker::function_info_list(tracker), index as usize);
            if !info.is_null() && strcmp((*info).name, name) == 0 {
                node = child;
                break;
            }
        }
        i += 1;
    }
    node
}

pub unsafe fn test_array_grow_left_trim() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    compile_run_str(
        c"var a = [];\nfor (var i = 0; i < 5; ++i)\n    a[i] = i;\nfor (var i = 0; i < 3; ++i)\n    a.shift();\n"
            .as_ptr(),
    );
    let mut names: [*const i8; 1] = [rt::EMPTY.as_ptr()];
    let tracker = heap_profiler::HeapProfiler::allocation_tracker(heap_profiler as *const heap_profiler::HeapProfiler);
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::print(AllocationTracker::trace_tree(tracker), tracker);
    let node = find_node(tracker, array_vector::<*const i8, 1>(&raw mut names));
    check_2!(node, c"node");
    check_ge_3!(AllocationTraceNode::allocation_count(node), 2, c"node->allocation_count() >= 2u");
    check_ge_3!(AllocationTraceNode::allocation_size(node), 4 * 5, c"node->allocation_size() >= 4u * 5u");
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_ARRAY_GROW_LEFT_TRIM: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_grow_left_trim() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_GROW_LEFT_TRIM.p(),
        Some(test_array_grow_left_trim),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ArrayGrowLeftTrim".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_GROW_LEFT_TRIM.p());
}

pub unsafe fn test_track_heap_allocations_with_inlining() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    compile_run_str(*RECORD_TRACE_TREE_SOURCE.p());
    let tracker = heap_profiler::HeapProfiler::allocation_tracker(heap_profiler as *const heap_profiler::HeapProfiler);
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::print(AllocationTracker::trace_tree(tracker), tracker);
    let mut names: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0_0".as_ptr()];
    let node = find_node(tracker, array_vector::<*const i8, 3>(&raw mut names));
    check_2!(node, c"node");
    // In lite mode, there is feedback and feedback metadata.
    let mut num_nodes = if (*V8_FLAGS.p()).lite_mode.to_bool() { 6i32 } else { 8i32 } as u32;
    // Without forced source position collection, there is no source position
    // table.
    if (*V8_FLAGS.p()).enable_lazy_source_positions.to_bool() {
        num_nodes = num_nodes.wrapping_sub(1);
    }
    check_ge_3!(AllocationTraceNode::allocation_count(node), num_nodes, c"node->allocation_count() >= num_nodes");
    check_ge_3!(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITH_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_heap_allocations_with_inlining() {
    CcTest::construct(
        REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITH_INLINING.p(),
        Some(test_track_heap_allocations_with_inlining),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackHeapAllocationsWithInlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITH_INLINING.p());
}

pub unsafe fn test_track_heap_allocations_without_inlining() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
    // Disable inlining
    FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size, 0);
    FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_small, 0);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    compile_run_str(*RECORD_TRACE_TREE_SOURCE.p());
    let tracker = heap_profiler::HeapProfiler::allocation_tracker(heap_profiler as *const heap_profiler::HeapProfiler);
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::print(AllocationTracker::trace_tree(tracker), tracker);
    let mut names: [*const i8; 5] =
        [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0_0".as_ptr(), c"f_0_1".as_ptr(), c"f_0_2".as_ptr()];
    let node = find_node(tracker, array_vector::<*const i8, 5>(&raw mut names));
    check_2!(node, c"node");
    check_ge_3!(AllocationTraceNode::allocation_count(node), 100, c"node->allocation_count() >= 100u");
    check_ge_3!(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITHOUT_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_heap_allocations_without_inlining() {
    CcTest::construct(
        REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITHOUT_INLINING.p(),
        Some(test_track_heap_allocations_without_inlining),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackHeapAllocationsWithoutInlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITHOUT_INLINING.p());
}

pub static INLINE_HEAP_ALLOCATION_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function f_0(x) {\n  return f_1(x+1);\n}\n%NeverOptimizeFunction(f_0);\nfunction f_1(x) {\n  return new f_2(x+1);\n}\n%NeverOptimizeFunction(f_1);\nfunction f_2(x) {\n  this.foo = x;\n}\nvar instances = [];\nfunction start() {\n  instances.push(f_0(0));\n}\n\nfor (var i = 0; i < 100; i++) start();\n".as_ptr());

pub unsafe fn test_track_bump_pointer_allocations() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let mut names: [*const i8; 4] = [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0".as_ptr(), c"f_1".as_ptr()];
    // First check that normally all allocations are recorded.
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    compile_run_str(*INLINE_HEAP_ALLOCATION_SOURCE.p());
    let tracker = heap_profiler::HeapProfiler::allocation_tracker(heap_profiler as *const heap_profiler::HeapProfiler);
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::print(AllocationTracker::trace_tree(tracker), tracker);
    let node = find_node(tracker, array_vector::<*const i8, 4>(&raw mut names));
    check_2!(node, c"node");
    check_ge_3!(AllocationTraceNode::allocation_count(node), 100, c"node->allocation_count() >= 100u");
    check_ge_3!(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    // Now check that not all allocations are tracked if we manually reenable
    // inline allocations.
    check!(
        FlagValues::SINGLE_GENERATION.to_bool() || !Heap::is_inline_allocation_enabled(CcTest::heap()),
        c"i::v8_flags.single_generation || !CcTest::heap()->IsInlineAllocationEnabled()"
    );
    Heap::enable_inline_allocation(CcTest::heap());
    compile_run_str(*INLINE_HEAP_ALLOCATION_SOURCE.p());
    let tracker = heap_profiler::HeapProfiler::allocation_tracker(heap_profiler as *const heap_profiler::HeapProfiler);
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::print(AllocationTracker::trace_tree(tracker), tracker);
    let node = find_node(tracker, array_vector::<*const i8, 4>(&raw mut names));
    check_2!(node, c"node");
    check_lt_2!(AllocationTraceNode::allocation_count(node), 100, c"node->allocation_count() < 100u");
    Heap::disable_inline_allocation(CcTest::heap());
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_TRACK_BUMP_POINTER_ALLOCATIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_bump_pointer_allocations() {
    CcTest::construct(
        REGISTER_TEST_TRACK_BUMP_POINTER_ALLOCATIONS.p(),
        Some(test_track_bump_pointer_allocations),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackBumpPointerAllocations".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_BUMP_POINTER_ALLOCATIONS.p());
}

pub unsafe fn test_track_v8_api_allocation() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let mut names: [*const i8; 1] = [c"(V8 API)".as_ptr()];
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    let o1 = Object::make(LocalContext::isolate(env));
    Object::clone(Local::<Object>::arrow(&raw const o1));
    let tracker = heap_profiler::HeapProfiler::allocation_tracker(heap_profiler as *const heap_profiler::HeapProfiler);
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    AllocationTraceTree::print(AllocationTracker::trace_tree(tracker), tracker);
    let node = find_node(tracker, array_vector::<*const i8, 1>(&raw mut names));
    check_2!(node, c"node");
    check_ge_3!(AllocationTraceNode::allocation_count(node), 2, c"node->allocation_count() >= 2u");
    check_ge_3!(
        AllocationTraceNode::allocation_size(node),
        4u32.wrapping_mul(AllocationTraceNode::allocation_count(node)),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_TRACK_V8_API_ALLOCATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_v8_api_allocation() {
    CcTest::construct(
        REGISTER_TEST_TRACK_V8_API_ALLOCATION.p(),
        Some(test_track_v8_api_allocation),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"TrackV8ApiAllocation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_V8_API_ALLOCATION.p());
}

pub unsafe fn test_array_buffer_and_array_buffer_view() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"arr1 = new Uint32Array(100);\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let arr1_obj =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"arr1".as_ptr());
    check_2!(arr1_obj, c"arr1_obj");
    let arr1_buffer = get_property(
        LocalContext::isolate(env),
        arr1_obj,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"buffer".as_ptr(),
    );
    check_2!(arr1_buffer, c"arr1_buffer");
    let backing_store = get_property(
        LocalContext::isolate(env),
        arr1_buffer,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"backing_store".as_ptr(),
    );
    check_2!(backing_store, c"backing_store");
    check_eq!(
        400,
        HeapGraphNode::get_shallow_size(backing_store) as i32,
        c"400 == static_cast<int>(backing_store->GetShallowSize())"
    );
}

pub static REGISTER_TEST_ARRAY_BUFFER_AND_ARRAY_BUFFER_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_buffer_and_array_buffer_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_AND_ARRAY_BUFFER_VIEW.p(),
        Some(test_array_buffer_and_array_buffer_view),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ArrayBufferAndArrayBufferView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_AND_ARRAY_BUFFER_VIEW.p());
}

pub unsafe fn get_retainers_count(snapshot: *const HeapSnapshot, node: *const HeapGraphNode) -> i32 {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let l = HeapSnapshot::get_nodes_count(snapshot);
    while i < l {
        let parent = HeapSnapshot::get_node(snapshot, i);
        let mut j: i32 = 0;
        let l2 = HeapGraphNode::get_children_count(parent);
        while j < l2 {
            if v8_profiler::HeapGraphEdge::get_to_node(HeapGraphNode::get_child(parent, j)) == node {
                count = count.wrapping_add(1);
            }
            j += 1;
        }
        i += 1;
    }
    count
}

pub unsafe fn test_array_buffer_shared_backing_store() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    let ab = ArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check_eq!(
        1024,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase) as i32,
        c"1024 == static_cast<int>(ab->ByteLength())"
    );
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store =
            ArrayBufferBase::get_backing_store(Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase)
    );
    check_eq!(
        1024,
        BackingStore::byte_length(backing_store.arrow()) as i32,
        c"1024 == static_cast<int>(backing_store->ByteLength())"
    );
    let data = BackingStore::data(backing_store.arrow());
    check_not_null!(data, c"(data) != nullptr");
    let ab2 = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::new_copy(backing_store));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"ab1".as_ptr())),
        Local::<Value>::from_local_array_buffer(ab),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"ab2".as_ptr())),
        Local::<Value>::from_local_array_buffer(ab2),
    ));
    let result = compile_run_str(c"ab2.byteLength".as_ptr());
    check_eq!(
        1024,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let ab1_node =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"ab1".as_ptr());
    check_2!(ab1_node, c"ab1_node");
    let ab1_data = get_property(
        LocalContext::isolate(env),
        ab1_node,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"backing_store".as_ptr(),
    );
    check_2!(ab1_data, c"ab1_data");
    let ab2_node =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"ab2".as_ptr());
    check_2!(ab2_node, c"ab2_node");
    let ab2_data = get_property(
        LocalContext::isolate(env),
        ab2_node,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"backing_store".as_ptr(),
    );
    check_2!(ab2_data, c"ab2_data");
    let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(ab1_data, ab2_data);
    rt::check!(_cmp, v8_fatal, c"ab1_data == ab2_data");
    check_eq!(2, get_retainers_count(snapshot, ab1_data), c"2 == GetRetainersCount(snapshot, ab1_data)");
}

pub static REGISTER_TEST_ARRAY_BUFFER_SHARED_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_buffer_shared_backing_store() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_SHARED_BACKING_STORE.p(),
        Some(test_array_buffer_shared_backing_store),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ArrayBufferSharedBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_SHARED_BACKING_STORE.p());
}

pub unsafe fn test_weak_containers() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    if !isolate::Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function foo(a) { return a.x; }\nobj = {x : 123};\n%PrepareFunctionForOptimization(foo);foo(obj);\nfoo(obj);\n%OptimizeFunctionOnNextCall(foo);\nfoo(obj);\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let obj =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"obj".as_ptr());
    check_2!(obj, c"obj");
    let map = get_property(LocalContext::isolate(env), obj, v8_profiler::HeapGraphEdgeType::Internal, c"map".as_ptr());
    check_2!(map, c"map");
    let dependent_code = get_property(
        LocalContext::isolate(env),
        map,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"dependent_code".as_ptr(),
    );
    if dependent_code.is_null() {
        return;
    }
    let count = HeapGraphNode::get_children_count(dependent_code);
    check_ne!(0, count, c"0 != count");
    for i in 0..count {
        let prop = HeapGraphNode::get_child(dependent_code, i);
        check!(
            matches!(v8_profiler::HeapGraphEdge::get_type(prop), v8_profiler::HeapGraphEdgeType::Internal)
                || matches!(v8_profiler::HeapGraphEdge::get_type(prop), v8_profiler::HeapGraphEdgeType::Weak),
            c"prop->GetType() == v8::HeapGraphEdge::kInternal || prop->GetType() == v8::HeapGraphEdge::kWeak"
        );
    }
}

pub static REGISTER_TEST_WEAK_CONTAINERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_weak_containers() {
    CcTest::construct(
        REGISTER_TEST_WEAK_CONTAINERS.p(),
        Some(test_weak_containers),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"WeakContainers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WEAK_CONTAINERS.p());
}

pub unsafe fn test_js_promise() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function A() {}\nfunction B() {}\nresolved = Promise.resolve(new A());\nrejected = Promise.reject(new B());\npending = new Promise(() => 0);\nchained = pending.then(A, B);\n".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let resolved = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"resolved".as_ptr(),
    );
    check_2!(
        get_property(
            LocalContext::isolate(env),
            resolved,
            v8_profiler::HeapGraphEdgeType::Internal,
            c"reactions_or_result".as_ptr()
        ),
        c"GetProperty(env.isolate(), resolved, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let rejected = get_property(
        LocalContext::isolate(env),
        global,
        v8_profiler::HeapGraphEdgeType::Property,
        c"rejected".as_ptr(),
    );
    check_2!(
        get_property(
            LocalContext::isolate(env),
            rejected,
            v8_profiler::HeapGraphEdgeType::Internal,
            c"reactions_or_result".as_ptr()
        ),
        c"GetProperty(env.isolate(), rejected, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let pending =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"pending".as_ptr());
    check_2!(
        get_property(
            LocalContext::isolate(env),
            pending,
            v8_profiler::HeapGraphEdgeType::Internal,
            c"reactions_or_result".as_ptr()
        ),
        c"GetProperty(env.isolate(), pending, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let object_names: [*const i8; 4] =
        [c"resolved".as_ptr(), c"rejected".as_ptr(), c"pending".as_ptr(), c"chained".as_ptr()];
    for object_name in rt::values_in(&raw const object_names) {
        let promise =
            get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, object_name);
        ensure_no_uninstrumented_internals(LocalContext::isolate(env), promise);
    }
}

pub static REGISTER_TEST_JS_PROMISE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_promise() {
    CcTest::construct(
        REGISTER_TEST_JS_PROMISE.p(),
        Some(test_js_promise),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"JSPromise".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_PROMISE.p());
}

pub unsafe fn test_heap_snapshot_script_context() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"class Foo{}; const foo = new Foo();".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_map =
        get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Internal, c"map".as_ptr());
    let map_map =
        get_property(LocalContext::isolate(env), global_map, v8_profiler::HeapGraphEdgeType::Internal, c"map".as_ptr());
    let native_context = get_property(
        LocalContext::isolate(env),
        map_map,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"native_context".as_ptr(),
    );
    let script_context_table = get_property(
        LocalContext::isolate(env),
        native_context,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"script_context_table".as_ptr(),
    );
    check_2!(script_context_table, c"script_context_table");
    let mut found_foo = false;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(script_context_table);
    while i < count {
        let context = v8_profiler::HeapGraphEdge::get_to_node(HeapGraphNode::get_child(script_context_table, i));
        let foo = get_property(
            LocalContext::isolate(env),
            context,
            v8_profiler::HeapGraphEdgeType::ContextVariable,
            c"foo".as_ptr(),
        );
        if !foo.is_null() {
            found_foo = true;
        }
        i += 1;
    }
    check!(found_foo, c"found_foo");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_script_context() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_CONTEXT.p(),
        Some(test_heap_snapshot_script_context),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotScriptContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_CONTEXT.p());
}

pub unsafe fn test_heap_snapshot_script_source_url() {
    // The source_url node of a script is named by the source URL, even if it is
    // long enough to be a sliced string. DevTools relies on this.
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"eval('globalThis.f = function f() {};\\n//# sourceURL=inside-direct-eval.js');".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let f = get_property(LocalContext::isolate(env), global, v8_profiler::HeapGraphEdgeType::Property, c"f".as_ptr());
    check_2!(f, c"f");
    let shared =
        get_property(LocalContext::isolate(env), f, v8_profiler::HeapGraphEdgeType::Internal, c"shared".as_ptr());
    check_2!(shared, c"shared");
    let script =
        get_property(LocalContext::isolate(env), shared, v8_profiler::HeapGraphEdgeType::Internal, c"script".as_ptr());
    check_2!(script, c"script");
    let source_url = get_property(
        LocalContext::isolate(env),
        script,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"source_url".as_ptr(),
    );
    check_2!(source_url, c"source_url");
    let _cmp = cmp_eq_impl_heap_graph_node_type(HeapGraphNodeType::String, HeapGraphNode::get_type(source_url));
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kString == source_url->GetType()");
    rt::object!(
        name = Utf8Value::construct(
            LocalContext::isolate(env),
            Local::<Value>::from_local(HeapGraphNode::get_name(source_url))
        )
    );
    check_eq!(
        0,
        strcmp(c"inside-direct-eval.js".as_ptr(), Utf8Value::deref(name)),
        c"0 == strcmp(\"inside-direct-eval.js\", *name)"
    );
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_SOURCE_URL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_script_source_url() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_SOURCE_URL.p(),
        Some(test_heap_snapshot_script_source_url),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotScriptSourceUrl".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_SOURCE_URL.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNode {
    pub base: EmbedderGraphNode,
    pub name: *const i8,
    pub size: usize,
    pub wrapper_node: *mut EmbedderGraphNode,
}

impl EmbedderNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderGraphNode::destroy(this as *mut EmbedderGraphNode); }

    #[inline]
    pub unsafe fn new(name: *const i8, size: usize, wrapper_node: *mut EmbedderGraphNode) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), name, size, wrapper_node };
        this.base.vptr = &raw const EMBEDDER_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Graph::Node overrides.
    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn size_in_bytes(this: *mut Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn wrapper_node(this: *mut Self) -> *mut EmbedderGraphNode { (*this).wrapper_node }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderNode),
    pub delete: unsafe fn(*mut EmbedderNode),
    pub name: unsafe fn(*mut EmbedderNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderNode) -> *const rt::c_void,
}

pub static EMBEDDER_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderNodeVtable {
        destroy: EmbedderNode::destroy,
        delete: |p0| unsafe {
            EmbedderNode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: EmbedderNode::name,
        size_in_bytes: EmbedderNode::size_in_bytes,
        wrapper_node: EmbedderNode::wrapper_node,
        is_root_node: |p0| unsafe { EmbedderGraphNode::is_root_node(p0 as *mut EmbedderGraphNode) },
        is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
        name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
        get_native_object: |p0| unsafe { EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode) },
        get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
        get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootNode {
    pub base: EmbedderNode,
}

impl EmbedderRootNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderNode::destroy(this as *mut EmbedderNode); }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self { base: EmbedderNode::new(name, 0, std::ptr::null_mut::<EmbedderGraphNode>()) };
        this.base.base.vptr = &raw const EMBEDDER_ROOT_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Graph::Node override.
    #[inline]
    pub unsafe fn is_root_node(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderRootNode),
    pub delete: unsafe fn(*mut EmbedderRootNode),
    pub name: unsafe fn(*mut EmbedderRootNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderRootNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderRootNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderRootNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderRootNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderRootNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderRootNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderRootNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderRootNode) -> *const rt::c_void,
}

pub static EMBEDDER_ROOT_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderRootNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderRootNodeVtable {
        destroy: EmbedderRootNode::destroy,
        delete: |p0| unsafe {
            EmbedderRootNode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: |p0| unsafe { EmbedderNode::name(p0 as *mut EmbedderNode) },
        size_in_bytes: |p0| unsafe { EmbedderNode::size_in_bytes(p0 as *mut EmbedderNode) },
        wrapper_node: |p0| unsafe { EmbedderNode::wrapper_node(p0 as *mut EmbedderNode) },
        is_root_node: EmbedderRootNode::is_root_node,
        is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
        name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
        get_native_object: |p0| unsafe { EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode) },
        get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
        get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
    },
},));

/// Used to pass the global object to the build_embedder_graph callback.
/// Otherwise, the callback has to iterate the global handles to find the
/// global object.
pub static GLOBAL_OBJECT_POINTER: rt::Global<*mut Local<Value>> = rt::Global::zeroed();

pub unsafe fn build_embedder_graph(v8_isolate: *mut Isolate, graph: *mut EmbedderGraph, data: *mut rt::c_void) {
    let global_node: *mut EmbedderGraphNode =
        EmbedderGraphImpl::v8_node(graph as *mut EmbedderGraphImpl, *GLOBAL_OBJECT_POINTER.p());
    let embedder_node_a: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeA".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_node_b: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeB".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_node_c: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeC".as_ptr(), 30, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_root: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<EmbedderRootNode>()) as *mut EmbedderRootNode,
                EmbedderRootNode::new(c"EmbedderRoot".as_ptr()),
            ))
            .base
            .base,
        ),
    );
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, global_node, embedder_node_a, std::ptr::null::<i8>());
    EmbedderGraphImpl::add_edge(
        graph as *mut EmbedderGraphImpl,
        embedder_node_a,
        embedder_node_b,
        std::ptr::null::<i8>(),
    );
    EmbedderGraphImpl::add_edge(
        graph as *mut EmbedderGraphImpl,
        embedder_root,
        embedder_node_c,
        std::ptr::null::<i8>(),
    );
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, embedder_node_c, global_node, std::ptr::null::<i8>());
}

pub unsafe fn check_embedder_graph_snapshot(isolate: *mut Isolate, snapshot: *const HeapSnapshot) {
    let global = get_global_object(snapshot, true);
    let embedder_node_a = get_child_by_name(global, c"EmbedderNodeA".as_ptr());
    let _cmp = cmp_eq_impl_i32_usize(10, get_size(embedder_node_a));
    rt::check!(_cmp, v8_fatal, c"10 == GetSize(embedder_node_A)");
    let embedder_node_b = get_child_by_name(embedder_node_a, c"EmbedderNodeB".as_ptr());
    let _cmp = cmp_eq_impl_i32_usize(20, get_size(embedder_node_b));
    rt::check!(_cmp, v8_fatal, c"20 == GetSize(embedder_node_B)");
    let gc_roots = get_root_child(snapshot, c"(GC roots)".as_ptr());
    check_2!(gc_roots, c"gc_roots");
    let embedder_root = get_child_by_name(gc_roots, c"EmbedderRoot".as_ptr());
    check_2!(embedder_root, c"embedder_root");
    let embedder_node_c = get_child_by_name(embedder_root, c"EmbedderNodeC".as_ptr());
    let _cmp = cmp_eq_impl_i32_usize(30, get_size(embedder_node_c));
    rt::check!(_cmp, v8_fatal, c"30 == GetSize(embedder_node_C)");
    let global_reference = get_child_by_name(embedder_node_c, c"Object [JSGlobalObject]".as_ptr());
    check_2!(global_reference, c"global_reference");
}

pub unsafe fn test_embedder_graph() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).heap_profiler_use_embedder_graph, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                contexts::Context::native_context(isolate::Isolate::context(isolate).arrow()).arrow(),
            )),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p() = &raw mut global_object;
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_snapshot(LocalContext::isolate(env), snapshot);
    *GLOBAL_OBJECT_POINTER.p() = std::ptr::null_mut::<Local<Value>>();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_GRAPH.p(),
        Some(test_embedder_graph),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraph".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH.p());
}

pub unsafe fn build_embedder_graph_with_named_edges(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let global_node: *mut EmbedderGraphNode =
        EmbedderGraphImpl::v8_node(graph as *mut EmbedderGraphImpl, *GLOBAL_OBJECT_POINTER.p());
    let embedder_node_a: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeA".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_node_b: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeB".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_node_c: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNodeC".as_ptr(), 30, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, global_node, embedder_node_a, c"global_to_a".as_ptr());
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, embedder_node_a, embedder_node_b, c"a_to_b".as_ptr());
    EmbedderGraphImpl::add_edge(
        graph as *mut EmbedderGraphImpl,
        embedder_node_b,
        embedder_node_c,
        std::ptr::null::<i8>(),
    );
}

pub unsafe fn check_embedder_graph_with_named_edges(isolate: *mut Isolate, snapshot: *const HeapSnapshot) {
    let global = get_global_object(snapshot, true);
    let global_to_a = get_edge_by_child_name(global, c"EmbedderNodeA".as_ptr());
    check_2!(global_to_a, c"global_to_a");
    let _cmp = cmp_eq_impl_heap_graph_edge_type(
        v8_profiler::HeapGraphEdgeType::Internal,
        v8_profiler::HeapGraphEdge::get_type(global_to_a),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == global_to_a->GetType()");
    check!(
        Value::is_string(Local::<Value>::arrow(&v8_profiler::HeapGraphEdge::get_name(global_to_a))),
        c"global_to_a->GetName()->IsString()"
    );
    check_eq!(
        0,
        strcmp(c"global_to_a".as_ptr(), get_name_heap_graph_edge(global_to_a)),
        c"0 == strcmp(\"global_to_a\", GetName(global_to_a))"
    );
    let embedder_node_a = v8_profiler::HeapGraphEdge::get_to_node(global_to_a);
    check_eq!(
        0,
        strcmp(c"EmbedderNodeA".as_ptr(), get_name(embedder_node_a)),
        c"0 == strcmp(\"EmbedderNodeA\", GetName(embedder_node_A))"
    );
    let _cmp = cmp_eq_impl_i32_usize(10, get_size(embedder_node_a));
    rt::check!(_cmp, v8_fatal, c"10 == GetSize(embedder_node_A)");
    let a_to_b = get_edge_by_child_name(embedder_node_a, c"EmbedderNodeB".as_ptr());
    check_2!(a_to_b, c"a_to_b");
    check!(
        Value::is_string(Local::<Value>::arrow(&v8_profiler::HeapGraphEdge::get_name(a_to_b))),
        c"a_to_b->GetName()->IsString()"
    );
    check_eq!(
        0,
        strcmp(c"a_to_b".as_ptr(), get_name_heap_graph_edge(a_to_b)),
        c"0 == strcmp(\"a_to_b\", GetName(a_to_b))"
    );
    let _cmp = cmp_eq_impl_heap_graph_edge_type(
        v8_profiler::HeapGraphEdgeType::Internal,
        v8_profiler::HeapGraphEdge::get_type(a_to_b),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == a_to_b->GetType()");
    let embedder_node_b = v8_profiler::HeapGraphEdge::get_to_node(a_to_b);
    check_eq!(
        0,
        strcmp(c"EmbedderNodeB".as_ptr(), get_name(embedder_node_b)),
        c"0 == strcmp(\"EmbedderNodeB\", GetName(embedder_node_B))"
    );
    let _cmp = cmp_eq_impl_i32_usize(20, get_size(embedder_node_b));
    rt::check!(_cmp, v8_fatal, c"20 == GetSize(embedder_node_B)");
    let b_to_c = get_edge_by_child_name(embedder_node_b, c"EmbedderNodeC".as_ptr());
    check_2!(b_to_c, c"b_to_c");
    check!(
        Value::is_number(Local::<Value>::arrow(&v8_profiler::HeapGraphEdge::get_name(b_to_c))),
        c"b_to_c->GetName()->IsNumber()"
    );
    let _cmp = cmp_eq_impl_heap_graph_edge_type(
        v8_profiler::HeapGraphEdgeType::Element,
        v8_profiler::HeapGraphEdge::get_type(b_to_c),
    );
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kElement == b_to_c->GetType()");
    let embedder_node_c = v8_profiler::HeapGraphEdge::get_to_node(b_to_c);
    check_eq!(
        0,
        strcmp(c"EmbedderNodeC".as_ptr(), get_name(embedder_node_c)),
        c"0 == strcmp(\"EmbedderNodeC\", GetName(embedder_node_C))"
    );
    let _cmp = cmp_eq_impl_i32_usize(30, get_size(embedder_node_c));
    rt::check!(_cmp, v8_fatal, c"30 == GetSize(embedder_node_C)");
}

pub unsafe fn test_embedder_graph_with_named_edges() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).heap_profiler_use_embedder_graph, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                contexts::Context::native_context(isolate::Isolate::context(isolate).arrow()).arrow(),
            )),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p() = &raw mut global_object;
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph_with_named_edges),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_with_named_edges(LocalContext::isolate(env), snapshot);
    *GLOBAL_OBJECT_POINTER.p() = std::ptr::null_mut::<Local<Value>>();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_WITH_NAMED_EDGES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_with_named_edges() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_GRAPH_WITH_NAMED_EDGES.p(),
        Some(test_embedder_graph_with_named_edges),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphWithNamedEdges".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_WITH_NAMED_EDGES.p());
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

pub unsafe fn check_embedder_graph_snapshot_with_context(
    isolate: *mut Isolate,
    snapshot: *const HeapSnapshot,
    context: *const GraphBuildingContext,
) {
    let global = get_global_object(snapshot, true);
    check_ge!((*context).counter, 1, c"context->counter >= 1");
    check_le_2!((*context).counter, 2, c"context->counter <= 2");
    let embedder_node_a = get_child_by_name(global, c"EmbedderNodeA".as_ptr());
    let _cmp = cmp_eq_impl_i32_usize(10, get_size(embedder_node_a));
    rt::check!(_cmp, v8_fatal, c"10 == GetSize(embedder_node_A)");
    let embedder_node_b = get_child_by_name(global, c"EmbedderNodeB".as_ptr());
    if (*context).counter == 2 {
        check_not_null!(embedder_node_b, c"(embedder_node_B) != nullptr");
        let _cmp = cmp_eq_impl_i32_usize(20, get_size(embedder_node_b));
        rt::check!(_cmp, v8_fatal, c"20 == GetSize(embedder_node_B)");
    } else {
        check_null!(embedder_node_b, c"(embedder_node_B) == nullptr");
    }
}

pub unsafe fn build_embedder_graph_with_context(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let context = data as *mut GraphBuildingContext;
    let global_node: *mut EmbedderGraphNode =
        EmbedderGraphImpl::v8_node(graph as *mut EmbedderGraphImpl, *GLOBAL_OBJECT_POINTER.p());
    check_ge!((*context).counter, 0, c"context->counter >= 0");
    check_le_2!((*context).counter, 1, c"context->counter <= 1");
    let v = (*context).counter;
    (*context).counter = v.wrapping_add(1);
    match v {
        0 => {
            let embedder_node_a: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
                graph as *mut EmbedderGraphImpl,
                UniquePtrEmbedderGraphNode::with_p(rt::new_at(
                    rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
                    EmbedderNode::new(c"EmbedderNodeA".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraphNode>()),
                ) as *mut EmbedderGraphNode),
            );
            EmbedderGraphImpl::add_edge(
                graph as *mut EmbedderGraphImpl,
                global_node,
                embedder_node_a,
                std::ptr::null::<i8>(),
            );
        }
        1 => {
            let embedder_node_b: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
                graph as *mut EmbedderGraphImpl,
                UniquePtrEmbedderGraphNode::with_p(rt::new_at(
                    rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
                    EmbedderNode::new(c"EmbedderNodeB".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraphNode>()),
                ) as *mut EmbedderGraphNode),
            );
            EmbedderGraphImpl::add_edge(
                graph as *mut EmbedderGraphImpl,
                global_node,
                embedder_node_b,
                std::ptr::null::<i8>(),
            );
        }
        _ => {}
    }
}

pub unsafe fn test_embedder_graph_multiple_callbacks() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).heap_profiler_use_embedder_graph, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                contexts::Context::native_context(isolate::Isolate::context(isolate).arrow()).arrow(),
            )),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p() = &raw mut global_object;
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let mut context = GraphBuildingContext::new();
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph_with_context),
        &raw mut context as *mut rt::c_void,
    );
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph_with_context),
        &raw mut context as *mut rt::c_void,
    );
    let mut snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check_eq!(context.counter, 2, c"context.counter == 2");
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_snapshot_with_context(LocalContext::isolate(env), snapshot, &raw const context);
    HeapProfiler::remove_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph_with_context),
        &raw mut context as *mut rt::c_void,
    );
    context.counter = 0;
    snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check_eq!(context.counter, 1, c"context.counter == 1");
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_snapshot_with_context(LocalContext::isolate(env), snapshot, &raw const context);
    *GLOBAL_OBJECT_POINTER.p() = std::ptr::null_mut::<Local<Value>>();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_MULTIPLE_CALLBACKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_multiple_callbacks() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_GRAPH_MULTIPLE_CALLBACKS.p(),
        Some(test_embedder_graph_multiple_callbacks),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphMultipleCallbacks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_MULTIPLE_CALLBACKS.p());
}

pub unsafe fn test_strong_handle_annotation() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    rt::scoped!(Persistent<Object>, handle1 = Persistent::<Object>::new());
    rt::scoped!(Persistent<Object>, handle2 = Persistent::<Object>::new());
    PersistentBase::<Object>::reset_with_isolate(
        &raw mut handle1.base,
        LocalContext::isolate(env),
        &Object::make(LocalContext::isolate(env)),
    );
    PersistentBase::<Object>::reset_with_isolate(
        &raw mut handle2.base,
        LocalContext::isolate(env),
        &Object::make(LocalContext::isolate(env)),
    );
    PersistentBase::<Object>::annotate_strong_retainer(&raw mut handle1.base, c"my_label".as_ptr());
    PersistentBase::<Object>::annotate_strong_retainer(&raw mut handle2.base, c"my_label".as_ptr());
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    let gc_roots = get_root_child(snapshot, c"(GC roots)".as_ptr());
    check_2!(gc_roots, c"gc_roots");
    let global_handles = get_child_by_name(gc_roots, c"(Global handles)".as_ptr());
    check_2!(global_handles, c"global_handles");
    let mut found: i32 = 0;
    let mut i: i32 = 0;
    let count = HeapGraphNode::get_children_count(global_handles);
    while i < count {
        {
            let edge = HeapGraphNode::get_child(global_handles, i);
            rt::object!(
                edge_name = Utf8Value::construct(CcTest::isolate(), v8_profiler::HeapGraphEdge::get_name(edge))
            );
            if ends_with(Utf8Value::deref(edge_name), c"my_label".as_ptr()) {
                found = found.wrapping_add(1);
            }
        }
        i += 1;
    }
    check_eq!(2, found, c"2 == found");
}

pub static REGISTER_TEST_STRONG_HANDLE_ANNOTATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_strong_handle_annotation() {
    CcTest::construct(
        REGISTER_TEST_STRONG_HANDLE_ANNOTATION.p(),
        Some(test_strong_handle_annotation),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"StrongHandleAnnotation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STRONG_HANDLE_ANNOTATION.p());
}

pub unsafe fn build_embedder_graph_with_wrapper_node(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let global_node: *mut EmbedderGraphNode =
        EmbedderGraphImpl::v8_node(graph as *mut EmbedderGraphImpl, *GLOBAL_OBJECT_POINTER.p());
    let wrapper_node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"WrapperNode / TAG".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNode".as_ptr(), 10, wrapper_node),
        ) as *mut EmbedderGraphNode),
    );
    let other_node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"OtherNode".as_ptr(), 20, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, global_node, embedder_node, std::ptr::null::<i8>());
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, wrapper_node, other_node, std::ptr::null::<i8>());
    let wrapper_node2: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"WrapperNode2".as_ptr(), 10, std::ptr::null_mut::<EmbedderGraphNode>()),
        ) as *mut EmbedderGraphNode),
    );
    let embedder_node2: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()) as *mut EmbedderNode,
            EmbedderNode::new(c"EmbedderNode2".as_ptr(), 10, wrapper_node2),
        ) as *mut EmbedderGraphNode),
    );
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, global_node, embedder_node2, std::ptr::null::<i8>());
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, embedder_node2, wrapper_node2, std::ptr::null::<i8>());
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, wrapper_node2, other_node, std::ptr::null::<i8>());
}

pub unsafe fn test_embedder_graph_with_wrapper_node() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).heap_profiler_use_embedder_graph, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                contexts::Context::native_context(isolate::Isolate::context(isolate).arrow()).arrow(),
            )),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p() = &raw mut global_object;
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph_with_wrapper_node),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let embedder_node = get_child_by_name(global, c"EmbedderNode / TAG".as_ptr());
    let mut other_node = get_child_by_name(embedder_node, c"OtherNode".as_ptr());
    check_2!(other_node, c"other_node");
    let wrapper_node = get_child_by_name(embedder_node, c"WrapperNode / TAG".as_ptr());
    check!(wrapper_node.is_null(), c"!wrapper_node");
    let embedder_node2 = get_child_by_name(global, c"EmbedderNode2".as_ptr());
    other_node = get_child_by_name(embedder_node2, c"OtherNode".as_ptr());
    check_2!(other_node, c"other_node");
    let wrapper_node2 = get_child_by_name(embedder_node, c"WrapperNode2".as_ptr());
    check!(wrapper_node2.is_null(), c"!wrapper_node2");
    *GLOBAL_OBJECT_POINTER.p() = std::ptr::null_mut::<Local<Value>>();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_WITH_WRAPPER_NODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_with_wrapper_node() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_GRAPH_WITH_WRAPPER_NODE.p(),
        Some(test_embedder_graph_with_wrapper_node),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphWithWrapperNode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_WITH_WRAPPER_NODE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeWithPrefix {
    pub base: EmbedderGraphNode,
    pub prefix: *const i8,
    pub name: *const i8,
}

impl EmbedderNodeWithPrefix {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderGraphNode::destroy(this as *mut EmbedderGraphNode); }

    #[inline]
    pub unsafe fn new(prefix: *const i8, name: *const i8) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), prefix, name };
        this.base.vptr = &raw const EMBEDDER_NODE_WITH_PREFIX_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Graph::Node overrides.
    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn size_in_bytes(this: *mut Self) -> usize { 0 }

    #[inline]
    pub unsafe fn name_prefix(this: *mut Self) -> *const i8 { (*this).prefix }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeWithPrefixVtable {
    pub destroy: unsafe fn(*mut EmbedderNodeWithPrefix),
    pub delete: unsafe fn(*mut EmbedderNodeWithPrefix),
    pub name: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderNodeWithPrefix) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderNodeWithPrefix) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderNodeWithPrefix) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderNodeWithPrefix) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderNodeWithPrefix) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderNodeWithPrefix) -> u8,
    pub get_address: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const rt::c_void,
}

pub static EMBEDDER_NODE_WITH_PREFIX_VTABLE: rt::Const<(rt::VTable<EmbedderNodeWithPrefixVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderNodeWithPrefixVtable {
            destroy: EmbedderNodeWithPrefix::destroy,
            delete: |p0| unsafe {
                EmbedderNodeWithPrefix::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            name: EmbedderNodeWithPrefix::name,
            size_in_bytes: EmbedderNodeWithPrefix::size_in_bytes,
            wrapper_node: |p0| unsafe { EmbedderGraphNode::wrapper_node(p0 as *mut EmbedderGraphNode) },
            is_root_node: |p0| unsafe { EmbedderGraphNode::is_root_node(p0 as *mut EmbedderGraphNode) },
            is_embedder_node: |p0| unsafe { EmbedderGraphNode::is_embedder_node(p0 as *mut EmbedderGraphNode) },
            name_prefix: EmbedderNodeWithPrefix::name_prefix,
            get_native_object: |p0| unsafe { EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode) },
            get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
            get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
        },
    },));

pub unsafe fn build_embedder_graph_with_prefix(
    v8_isolate: *mut Isolate,
    graph: *mut EmbedderGraph,
    data: *mut rt::c_void,
) {
    let global_node: *mut EmbedderGraphNode =
        EmbedderGraphImpl::v8_node(graph as *mut EmbedderGraphImpl, *GLOBAL_OBJECT_POINTER.p());
    let node: *mut EmbedderGraphNode = EmbedderGraphImpl::add_node(
        graph as *mut EmbedderGraphImpl,
        UniquePtrEmbedderGraphNode::with_p(rt::new_at(
            rt::operator_new(size_of::<EmbedderNodeWithPrefix>()) as *mut EmbedderNodeWithPrefix,
            EmbedderNodeWithPrefix::new(c"Detached".as_ptr(), c"Node".as_ptr()),
        ) as *mut EmbedderGraphNode),
    );
    EmbedderGraphImpl::add_edge(graph as *mut EmbedderGraphImpl, global_node, node, std::ptr::null::<i8>());
}

pub unsafe fn test_embedder_graph_with_prefix() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).heap_profiler_use_embedder_graph, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let isolate = LocalContext::isolate(env) as *mut isolate::Isolate;
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                contexts::Context::native_context(isolate::Isolate::context(isolate).arrow()).arrow(),
            )),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p() = &raw mut global_object;
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::add_build_embedder_graph_callback(
        heap_profiler,
        Some(build_embedder_graph_with_prefix),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let node = get_child_by_name(global, c"Detached Node".as_ptr());
    check_2!(node, c"node");
    *GLOBAL_OBJECT_POINTER.p() = std::ptr::null_mut::<Local<Value>>();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_WITH_PREFIX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_with_prefix() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_GRAPH_WITH_PREFIX.p(),
        Some(test_embedder_graph_with_prefix),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"EmbedderGraphWithPrefix".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_WITH_PREFIX.p());
}

#[inline]
pub unsafe fn to_address(n: i32) -> usize { n as usize }

pub unsafe fn test_address_to_trace_map() {
    rt::object!(map = AddressToTraceMap::construct());
    check_eq_2!(
        0,
        AddressToTraceMap::get_trace_node_id(map, to_address(150)),
        c"0u == map.GetTraceNodeId(ToAddress(150))"
    );
    // [0x100, 0x200) -> 1
    AddressToTraceMap::add_range(map, to_address(0x100), 0x100, 1);
    check_eq_2!(
        0,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x50)),
        c"0u == map.GetTraceNodeId(ToAddress(0x50))"
    );
    check_eq_2!(
        1,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x100)),
        c"1u == map.GetTraceNodeId(ToAddress(0x100))"
    );
    check_eq_2!(
        1,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x150)),
        c"1u == map.GetTraceNodeId(ToAddress(0x150))"
    );
    check_eq_2!(
        0,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x100 + 0x100)),
        c"0u == map.GetTraceNodeId(ToAddress(0x100 + 0x100))"
    );
    let _cmp = cmp_eq_impl_usize(1, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"1u == map.size()");
    // [0x100, 0x200) -> 1, [0x200, 0x300) -> 2
    AddressToTraceMap::add_range(map, to_address(0x200), 0x100, 2);
    check_eq_2!(
        2,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x2A0)),
        c"2u == map.GetTraceNodeId(ToAddress(0x2A0))"
    );
    let _cmp = cmp_eq_impl_usize(2, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"2u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x280) -> 3, [0x280, 0x300) -> 2
    AddressToTraceMap::add_range(map, to_address(0x180), 0x100, 3);
    check_eq_2!(
        1,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x17F)),
        c"1u == map.GetTraceNodeId(ToAddress(0x17F))"
    );
    check_eq_2!(
        2,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x280)),
        c"2u == map.GetTraceNodeId(ToAddress(0x280))"
    );
    check_eq_2!(
        3,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x180)),
        c"3u == map.GetTraceNodeId(ToAddress(0x180))"
    );
    let _cmp = cmp_eq_impl_usize(3, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"3u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x280) -> 3, [0x280, 0x300) -> 2,
    // [0x400, 0x500) -> 4
    AddressToTraceMap::add_range(map, to_address(0x400), 0x100, 4);
    check_eq_2!(
        1,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x17F)),
        c"1u == map.GetTraceNodeId(ToAddress(0x17F))"
    );
    check_eq_2!(
        2,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x280)),
        c"2u == map.GetTraceNodeId(ToAddress(0x280))"
    );
    check_eq_2!(
        3,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x180)),
        c"3u == map.GetTraceNodeId(ToAddress(0x180))"
    );
    check_eq_2!(
        4,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x450)),
        c"4u == map.GetTraceNodeId(ToAddress(0x450))"
    );
    check_eq_2!(
        0,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x500)),
        c"0u == map.GetTraceNodeId(ToAddress(0x500))"
    );
    check_eq_2!(
        0,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x350)),
        c"0u == map.GetTraceNodeId(ToAddress(0x350))"
    );
    let _cmp = cmp_eq_impl_usize(4, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"4u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x200) -> 3, [0x200, 0x600) -> 5
    AddressToTraceMap::add_range(map, to_address(0x200), 0x400, 5);
    check_eq_2!(
        5,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x200)),
        c"5u == map.GetTraceNodeId(ToAddress(0x200))"
    );
    check_eq_2!(
        5,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x400)),
        c"5u == map.GetTraceNodeId(ToAddress(0x400))"
    );
    let _cmp = cmp_eq_impl_usize(3, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"3u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x200) -> 7, [0x200, 0x600) ->5
    AddressToTraceMap::add_range(map, to_address(0x180), 0x80, 6);
    AddressToTraceMap::add_range(map, to_address(0x180), 0x80, 7);
    check_eq_2!(
        7,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x180)),
        c"7u == map.GetTraceNodeId(ToAddress(0x180))"
    );
    check_eq_2!(
        5,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x200)),
        c"5u == map.GetTraceNodeId(ToAddress(0x200))"
    );
    let _cmp = cmp_eq_impl_usize(3, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"3u == map.size()");
    AddressToTraceMap::clear(map);
    let _cmp = cmp_eq_impl_usize(0, AddressToTraceMap::size(map));
    rt::check!(_cmp, v8_fatal, c"0u == map.size()");
    check_eq_2!(
        0,
        AddressToTraceMap::get_trace_node_id(map, to_address(0x400)),
        c"0u == map.GetTraceNodeId(ToAddress(0x400))"
    );
}

pub static REGISTER_TEST_ADDRESS_TO_TRACE_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_address_to_trace_map() {
    CcTest::construct(
        REGISTER_TEST_ADDRESS_TO_TRACE_MAP.p(),
        Some(test_address_to_trace_map),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AddressToTraceMap".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ADDRESS_TO_TRACE_MAP.p());
}

pub unsafe fn find_allocation_profile_node(
    isolate: *mut Isolate,
    profile: *mut AllocationProfile,
    names: Vector<*const i8>,
) -> *const AllocationProfileNode {
    let mut node: *mut AllocationProfileNode = sampling_heap_profiler::AllocationProfile::get_root_node(
        profile as *mut sampling_heap_profiler::AllocationProfile,
    );
    let mut i: i32 = 0;
    while !node.is_null() && i < names.length() {
        {
            let name = *names.index(i as usize);
            rt::object!(children = VectorAllocationProfileNode::construct_copy(&raw const (*node).children));
            node = std::ptr::null_mut::<AllocationProfileNode>();
            for child in rt::values(
                VectorAllocationProfileNode::begin(children).__i,
                VectorAllocationProfileNode::end(children).__i,
            ) {
                rt::object!(child_name = Utf8Value::construct(isolate, Local::<Value>::from_local((*child).name)));
                if strcmp(Utf8Value::deref(child_name), name) == 0 {
                    node = child;
                    break;
                }
            }
        }
        i += 1;
    }
    node
}

pub unsafe fn check_no_zero_count_nodes(node: *mut AllocationProfileNode) {
    for alloc_ in rt::values(
        VectorAllocationProfileAllocation::begin(&raw mut (*node).allocations).__i,
        VectorAllocationProfileAllocation::end(&raw mut (*node).allocations).__i,
    ) {
        let _cmp = cmp_gt_impl_lhs_u32(alloc_.count, 0);
        rt::check!(_cmp, v8_fatal, c"alloc.count > 0u");
    }
    for child in rt::values(
        VectorAllocationProfileNode::begin(&raw mut (*node).children).__i,
        VectorAllocationProfileNode::end(&raw mut (*node).children).__i,
    ) {
        check_no_zero_count_nodes(child);
    }
}

pub unsafe fn number_of_allocations(node: *const AllocationProfileNode) -> i32 {
    let mut count: i32 = 0;
    for allocation in rt::values(
        VectorAllocationProfileAllocation::begin_const(&raw const (*node).allocations).__i,
        VectorAllocationProfileAllocation::end_const(&raw const (*node).allocations).__i,
    ) {
        count = count.wrapping_add(allocation.count as i32);
    }
    count
}

pub static SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT: rt::Global<*const i8> = rt::Global::new(c"var A = [];\nfunction bar(size) { return new Array(size); }\n%NeverOptimizeFunction(bar);\nvar foo = function() {\n  for (var i = 0; i < 2048; ++i) {\n    A[i] = bar(1024);\n  }\n}\nfoo();".as_ptr());

pub unsafe fn test_sampling_heap_profiler() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    // Sample should be empty if requested before sampling has started.
    let mut profile = HeapProfiler::get_allocation_profile(heap_profiler);
    check_null!(profile, c"(profile) == nullptr");
    {
        HeapProfiler::start_sampling_heap_profiler(heap_profiler, 1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
        rt::scoped!(
            UniquePtrAllocationProfile,
            profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
        );
        rt::check!(profile.to_bool(), v8_fatal, c"profile");
        let mut names: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"foo".as_ptr(), c"bar".as_ptr()];
        let node_bar = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 3>(&raw mut names),
        );
        check_2!(node_bar, c"node_bar");
        HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    }
    // Samples should get cleared once sampling is stopped.
    let mut profile = HeapProfiler::get_allocation_profile(heap_profiler);
    check_null!(profile, c"(profile) == nullptr");
    // A more complicated test cases with deeper call graph and dynamically
    // generated function names.
    {
        HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*RECORD_TRACE_TREE_SOURCE.p());
        rt::scoped!(
            UniquePtrAllocationProfile,
            profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
        );
        rt::check!(profile.to_bool(), v8_fatal, c"profile");
        let mut names1: [*const i8; 5] =
            [rt::EMPTY.as_ptr(), c"start".as_ptr(), c"f_0_0".as_ptr(), c"f_0_1".as_ptr(), c"f_0_2".as_ptr()];
        let node1 = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 5>(&raw mut names1),
        );
        check_2!(node1, c"node1");
        let mut names2: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"generateFunctions".as_ptr()];
        let node2 = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 2>(&raw mut names2),
        );
        check_2!(node2, c"node2");
        HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    }
    // A test case with scripts unloaded before profile gathered
    {
        HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(c"for (var i = 0; i < 1024; i++) {\n  eval(\"new Array(100)\");\n}\n".as_ptr());
        invoke_major_gc(CcTest::heap());
        rt::scoped!(
            UniquePtrAllocationProfile,
            profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
        );
        rt::check!(profile.to_bool(), v8_fatal, c"profile");
        let object = profile.arrow();
        check_no_zero_count_nodes(sampling_heap_profiler::AllocationProfile::get_root_node(
            object as *mut sampling_heap_profiler::AllocationProfile,
        ));
        HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    }
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER.p(),
        Some(test_sampling_heap_profiler),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER.p());
}

pub unsafe fn test_sampling_heap_profiler_rate_agnostic_estimates() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Disable compilation cache to force compilation in both cases
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compilation_cache, false);
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    // stress_incremental_marking adds randomness to the test.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false);
    // warmup compilation
    compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
    let count_1024: i32;
    {
        HeapProfiler::start_sampling_heap_profiler(heap_profiler, 1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
        rt::scoped!(
            UniquePtrAllocationProfile,
            profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
        );
        rt::check!(profile.to_bool(), v8_fatal, c"profile");
        let mut path_to_foo: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"foo".as_ptr()];
        let node_foo = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 2>(&raw mut path_to_foo),
        );
        check_2!(node_foo, c"node_foo");
        let mut path_to_bar: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"foo".as_ptr(), c"bar".as_ptr()];
        let node_bar = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 3>(&raw mut path_to_bar),
        );
        check_2!(node_bar, c"node_bar");
        // Function bar can be inlined in foo.
        count_1024 = number_of_allocations(node_foo).wrapping_add(number_of_allocations(node_bar));
        HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    }
    // Sampling at a higher rate should give us similar numbers of objects.
    {
        HeapProfiler::start_sampling_heap_profiler(heap_profiler, 128, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
        rt::scoped!(
            UniquePtrAllocationProfile,
            profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
        );
        rt::check!(profile.to_bool(), v8_fatal, c"profile");
        let mut path_to_foo: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"foo".as_ptr()];
        let node_foo = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 2>(&raw mut path_to_foo),
        );
        check_2!(node_foo, c"node_foo");
        let mut path_to_bar: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"foo".as_ptr(), c"bar".as_ptr()];
        let node_bar = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 3>(&raw mut path_to_bar),
        );
        check_2!(node_bar, c"node_bar");
        // Function bar can be inlined in foo.
        let count_128 = number_of_allocations(node_foo).wrapping_add(number_of_allocations(node_bar));
        // We should have similar unsampled counts of allocations. Though
        // we will sample different numbers of objects at different rates,
        // the unsampling process should produce similar final estimates
        // at the true number of allocations. However, the process to
        // determine these unsampled counts is probabilisitic so we need to
        // account for error.
        let max_count = count_128.max(count_1024) as f64;
        let min_count = count_128.min(count_1024) as f64;
        let percent_difference = (max_count - min_count) / min_count;
        let _cmp = cmp_lt_impl(percent_difference, 0.1);
        rt::check!(_cmp, v8_fatal, c"percent_difference < 0.1");
        HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    }
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_RATE_AGNOSTIC_ESTIMATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_rate_agnostic_estimates() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_RATE_AGNOSTIC_ESTIMATES.p(),
        Some(test_sampling_heap_profiler_rate_agnostic_estimates),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerRateAgnosticEstimates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_RATE_AGNOSTIC_ESTIMATES.p());
}

pub unsafe fn test_sampling_heap_profiler_api_allocation() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::start_sampling_heap_profiler(heap_profiler, 256, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    for _ in 0..8i32 * 1024 {
        Object::make(LocalContext::isolate(env));
    }
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let mut names: [*const i8; 1] = [c"(V8 API)".as_ptr()];
    let node = find_allocation_profile_node(
        LocalContext::isolate(env),
        profile.get(),
        array_vector::<*const i8, 1>(&raw mut names),
    );
    check_2!(node, c"node");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_ALLOCATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_api_allocation() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_ALLOCATION.p(),
        Some(test_sampling_heap_profiler_api_allocation),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerApiAllocation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_ALLOCATION.p());
}

pub unsafe fn test_sampling_heap_profiler_api_samples() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::start_sampling_heap_profiler(heap_profiler, 1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    let count = (8i32 * 1024) as usize;
    for _ in 0..count {
        Object::make(LocalContext::isolate(env));
    }
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    rt::scoped!(VectorAllocationProfileNode, nodes_to_visit = VectorAllocationProfileNode::new());
    rt::scoped!(UnorderedSetU32, node_ids = UnorderedSetU32::new());
    let object = profile.arrow();
    VectorAllocationProfileNode::push_back_move_move(
        &raw mut nodes_to_visit,
        sampling_heap_profiler::AllocationProfile::get_root_node(
            object as *mut sampling_heap_profiler::AllocationProfile,
        ),
    );
    while !VectorAllocationProfileNode::empty(&raw const nodes_to_visit) {
        let node = *VectorAllocationProfileNode::back(&raw mut nodes_to_visit);
        VectorAllocationProfileNode::pop_back(&raw mut nodes_to_visit);
        let _cmp = cmp_lt_impl_i32_u32(0, (*node).node_id);
        rt::check!(_cmp, v8_fatal, c"0 < node->node_id");
        let _cmp = cmp_eq_impl_i32_usize(0, UnorderedSetU32::count(&raw const node_ids, &raw const (*node).node_id));
        rt::check!(_cmp, v8_fatal, c"0 == node_ids.count(node->node_id)");
        UnorderedSetU32::insert_x_u32(&raw mut node_ids, &raw const (*node).node_id);
        VectorAllocationProfileNode::insert_with_last(
            &raw mut nodes_to_visit,
            __wrap_iter::<*const *mut AllocationProfileNode>::from_ptr(VectorAllocationProfileNode::end(
                &raw mut nodes_to_visit,
            )),
            VectorAllocationProfileNode::begin(&raw mut (*node).children),
            VectorAllocationProfileNode::end(&raw mut (*node).children),
        );
    }
    let mut total_size: usize = 0;
    rt::scoped!(UnorderedSetUsize, samples_set = UnorderedSetUsize::new());
    let object_2 = profile.arrow();
    let range: *const VectorAllocationProfileSample = sampling_heap_profiler::AllocationProfile::get_samples(
        object_2 as *mut sampling_heap_profiler::AllocationProfile,
    );
    for sample in rt::each(
        VectorAllocationProfileSample::begin_const(range).__i,
        VectorAllocationProfileSample::end_const(range).__i,
    ) {
        total_size = total_size.wrapping_add((*sample).size.wrapping_mul((*sample).count as usize));
        let _cmp =
            cmp_eq_impl_i32_usize(0, UnorderedSetUsize::count(&raw const samples_set, &raw const (*sample).sample_id));
        rt::check!(_cmp, v8_fatal, c"0 == samples_set.count(sample.sample_id)");
        let _cmp = cmp_eq_impl_i32_usize(1, UnorderedSetU32::count(&raw const node_ids, &raw const (*sample).node_id));
        rt::check!(_cmp, v8_fatal, c"1 == node_ids.count(sample.node_id)");
        check_gt_4!((*sample).node_id, 0, c"sample.node_id > 0");
        check_gt_3!((*sample).sample_id, 0, c"sample.sample_id > 0");
        UnorderedSetUsize::insert_x(&raw mut samples_set, &raw const (*sample).sample_id);
    }
    let object_size = total_size / count;
    check_ge_2!(object_size, size_of::<*mut rt::c_void>() * 2, c"object_size >= sizeof(void*) * 2");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_SAMPLES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_api_samples() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_SAMPLES.p(),
        Some(test_sampling_heap_profiler_api_samples),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerApiSamples".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_SAMPLES.p());
}

pub unsafe fn test_sampling_heap_profiler_set_interval() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    let initial_interval: usize = 1024;
    let updated_interval: usize = 4096;
    HeapProfiler::start_sampling_heap_profiler(
        heap_profiler,
        initial_interval,
        16,
        HeapProfiler::SAMPLING_NO_FLAGS,
        None,
    );
    compile_run_str(c"for (var i = 0; i < 1024; i++) new Array(64);".as_ptr());
    rt::object!(
        VectorAllocationProfileSample,
        samples_before = HeapProfiler::get_sampling_heap_profiler_samples(heap_profiler)
    );
    let _cmp = cmp_gt_impl_lhs_usize(VectorAllocationProfileSample::size(samples_before), 0);
    rt::check!(_cmp, v8_fatal, c"samples_before.size() > 0u");
    let mut max_id_before: usize = 0;
    for s in rt::each(
        VectorAllocationProfileSample::begin(samples_before).__i,
        VectorAllocationProfileSample::end(samples_before).__i,
    ) {
        check_eq_3!(initial_interval, (*s).sample_interval, c"initial_interval == s.sample_interval");
        if (*s).sample_id > max_id_before {
            max_id_before = (*s).sample_id;
        }
    }
    HeapProfiler::set_sampling_heap_profiler_interval(heap_profiler, updated_interval);
    compile_run_str(c"for (var i = 0; i < 1024; i++) new Array(64);".as_ptr());
    let mut saw_new_sample = false;
    {
        rt::object!(
            VectorAllocationProfileSample,
            range = HeapProfiler::get_sampling_heap_profiler_samples(heap_profiler)
        );
        for s in
            rt::each(VectorAllocationProfileSample::begin(range).__i, VectorAllocationProfileSample::end(range).__i)
        {
            if (*s).sample_id > max_id_before {
                check_eq_3!(updated_interval, (*s).sample_interval, c"updated_interval == s.sample_interval");
                saw_new_sample = true;
            } else {
                check_eq_3!(initial_interval, (*s).sample_interval, c"initial_interval == s.sample_interval");
            }
        }
    }
    check!(saw_new_sample, c"saw_new_sample");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_set_interval() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL.p(),
        Some(test_sampling_heap_profiler_set_interval),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSetInterval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_interval_survives_gc() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    let interval: usize = 1024;
    HeapProfiler::start_sampling_heap_profiler(
        heap_profiler,
        interval,
        16,
        HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC,
        None,
    );
    compile_run_str(c"for (var i = 0; i < 1024; i++) new Array(64);".as_ptr());
    invoke_major_gc(CcTest::heap());
    let mut saw_dead = false;
    {
        rt::object!(
            VectorAllocationProfileSample,
            range = HeapProfiler::get_sampling_heap_profiler_samples(heap_profiler)
        );
        for s in
            rt::each(VectorAllocationProfileSample::begin(range).__i, VectorAllocationProfileSample::end(range).__i)
        {
            check_eq_3!(interval, (*s).sample_interval, c"interval == s.sample_interval");
            if !(*s).is_live {
                saw_dead = true;
            }
        }
    }
    check!(saw_dead, c"saw_dead");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_INTERVAL_SURVIVES_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_interval_survives_gc() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_INTERVAL_SURVIVES_GC.p(),
        Some(test_sampling_heap_profiler_sample_interval_survives_gc),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleIntervalSurvivesGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_INTERVAL_SURVIVES_GC.p());
}

pub unsafe fn test_sampling_heap_profiler_set_interval_noop() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Safe before Start.
    HeapProfiler::set_sampling_heap_profiler_interval(heap_profiler, 2048);
    let _cmp: bool = {
        rt::temp!(t, VectorAllocationProfileSample);
        HeapProfiler::get_sampling_heap_profiler_samples(t.p(), heap_profiler);
        cmp_eq_impl_usize(0, VectorAllocationProfileSample::size(t.live()))
    };
    rt::check!(_cmp, v8_fatal, c"0u == heap_profiler->GetSamplingHeapProfilerSamples().size()");
    // Safe after Stop.
    HeapProfiler::start_sampling_heap_profiler(heap_profiler, 1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    HeapProfiler::set_sampling_heap_profiler_interval(heap_profiler, 2048);
    let _cmp: bool = {
        rt::temp!(t, VectorAllocationProfileSample);
        HeapProfiler::get_sampling_heap_profiler_samples(t.p(), heap_profiler);
        cmp_eq_impl_usize(0, VectorAllocationProfileSample::size(t.live()))
    };
    rt::check!(_cmp, v8_fatal, c"0u == heap_profiler->GetSamplingHeapProfilerSamples().size()");
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL_NOOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_set_interval_noop() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL_NOOP.p(),
        Some(test_sampling_heap_profiler_set_interval_noop),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSetIntervalNoop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL_NOOP.p());
}

pub unsafe fn test_sampling_heap_profiler_left_trimming() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    compile_run_str(c"for (var j = 0; j < 500; ++j) {\n  var a = [];\n  for (var i = 0; i < 5; ++i)\n      a[i] = i;\n  for (var i = 0; i < 3; ++i)\n      a.shift();\n}\n".as_ptr());
    invoke_minor_gc(CcTest::heap());
    // Should not crash.

    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_LEFT_TRIMMING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_left_trimming() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_LEFT_TRIMMING.p(),
        Some(test_sampling_heap_profiler_left_trimming),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerLeftTrimming".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_LEFT_TRIMMING.p());
}

pub unsafe fn test_sampling_heap_profiler_large_interval() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::start_sampling_heap_profiler(
        heap_profiler,
        (512i32 * 1024) as usize,
        16,
        HeapProfiler::SAMPLING_NO_FLAGS,
        None,
    );
    for _ in 0..8i32 * 1024 {
        FactoryBase::<Factory>::new_fixed_array(
            isolate::Isolate::factory(CcTest::i_isolate()) as *mut FactoryBase<Factory>,
            1024,
            AllocationType::Young,
            AllocationHint::new(),
        );
    }
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let mut names: [*const i8; 1] = [c"(IDLE)".as_ptr()];
    let node = find_allocation_profile_node(
        LocalContext::isolate(env),
        profile.get(),
        array_vector::<*const i8, 1>(&raw mut names),
    );
    check_2!(node, c"node");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_LARGE_INTERVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_large_interval() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_LARGE_INTERVAL.p(),
        Some(test_sampling_heap_profiler_large_interval),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerLargeInterval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_LARGE_INTERVAL.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_without_gc_flags() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::start_sampling_heap_profiler(heap_profiler, 1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    // Allocate objects that will be retained
    compile_run_str(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\n".as_ptr());
    compile_run_str(c"for (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let object = profile.arrow();
    let samples: *const VectorAllocationProfileSample = sampling_heap_profiler::AllocationProfile::get_samples(
        object as *mut sampling_heap_profiler::AllocationProfile,
    );
    check!(!VectorAllocationProfileSample::empty(samples), c"!samples.empty()");
    for sample in rt::each(
        VectorAllocationProfileSample::begin_const(samples).__i,
        VectorAllocationProfileSample::end_const(samples).__i,
    ) {
        check!((*sample).is_live, c"sample.is_live");
    }
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_WITHOUT_GC_FLAGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_without_gc_flags() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_WITHOUT_GC_FLAGS.p(),
        Some(test_sampling_heap_profiler_sample_without_gc_flags),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleWithoutGCFlags".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_WITHOUT_GC_FLAGS.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_is_live() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    HeapProfiler::start_sampling_heap_profiler(
        heap_profiler,
        64,
        16,
        HeapProfiler::SAMPLING_FORCE_GC | HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC,
        None,
    );
    // Allocate objects that will be retained
    compile_run_str(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\n".as_ptr());
    compile_run_str(c"for (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let object = profile.arrow();
    let samples: *const VectorAllocationProfileSample = sampling_heap_profiler::AllocationProfile::get_samples(
        object as *mut sampling_heap_profiler::AllocationProfile,
    );
    check!(!VectorAllocationProfileSample::empty(samples), c"!samples.empty()");
    let mut live_samples: i32 = 0;
    let mut dead_samples: i32 = 0;
    for sample in rt::each(
        VectorAllocationProfileSample::begin_const(samples).__i,
        VectorAllocationProfileSample::end_const(samples).__i,
    ) {
        if (*sample).is_live {
            live_samples = live_samples.wrapping_add(1);
        } else {
            dead_samples = dead_samples.wrapping_add(1);
        }
    }
    // We expect both retained and collected allocations in this profile.
    check_gt!(live_samples, 0, c"live_samples > 0");
    check_gt!(dead_samples, 0, c"dead_samples > 0");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_IS_LIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_is_live() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_IS_LIVE.p(),
        Some(test_sampling_heap_profiler_sample_is_live),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleIsLive".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_IS_LIVE.p());
}

pub static SAMPLE_CONTEXT_CALLS: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn counting_sample_context_extractor(p1: *mut Isolate) -> *mut rt::c_void {
    *SAMPLE_CONTEXT_CALLS.p() = (*SAMPLE_CONTEXT_CALLS.p()).wrapping_add(1);
    (*SAMPLE_CONTEXT_CALLS.p() << 1) as *mut rt::c_void
}

pub unsafe fn null_sample_context_extractor(p1: *mut Isolate) -> *mut rt::c_void {
    *SAMPLE_CONTEXT_CALLS.p() = (*SAMPLE_CONTEXT_CALLS.p()).wrapping_add(1);
    std::ptr::null_mut::<rt::c_void>()
}

/// Checks that each sample's context is the one the counting extractor returned
/// for it, and returns the number of samples whose object was collected.
pub unsafe fn check_counting_sample_contexts(samples: *const VectorAllocationProfileSample) -> usize {
    check!(!VectorAllocationProfileSample::empty(samples), c"!samples.empty()");
    let mut dead_samples: usize = 0;
    for sample in rt::each(
        VectorAllocationProfileSample::begin_const(samples).__i,
        VectorAllocationProfileSample::end_const(samples).__i,
    ) {
        // Sample ids and extractor calls both count from 1.
        let _cmp = cmp_eq_impl_void(((*sample).sample_id << 1) as *mut rt::c_void, (*sample).context);
        rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(sample.sample_id << 1) == sample.context");
        if !(*sample).is_live {
            dead_samples = dead_samples.wrapping_add(1);
        }
    }
    dead_samples
}

pub unsafe fn test_sampling_heap_profiler_sample_context() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    *SAMPLE_CONTEXT_CALLS.p() = 0;
    check!(HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_FORCE_GC | HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC | HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC, Some(counting_sample_context_extractor)), c"heap_profiler->StartSamplingHeapProfiler( 64, 16, static_cast<v8::HeapProfiler::SamplingFlags>( v8::HeapProfiler::kSamplingForceGC | v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC | v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC), CountingSampleContextExtractor)");
    compile_run_str(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\nfor (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let object = profile.arrow();
    let _cmp = cmp_gt_impl_lhs_i32::<usize>(
        check_counting_sample_contexts(sampling_heap_profiler::AllocationProfile::get_samples(
            object as *mut sampling_heap_profiler::AllocationProfile,
        )),
        0,
    );
    rt::check!(_cmp, v8_fatal, c"CheckCountingSampleContexts(profile->GetSamples()) > 0");
    {
        rt::temp!(t, VectorAllocationProfileSample);
        HeapProfiler::get_sampling_heap_profiler_samples(t.p(), heap_profiler);
        check_counting_sample_contexts(t.live());
    }
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_context() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT.p(),
        Some(test_sampling_heap_profiler_sample_context),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_context_minor_gc() {
    // The samples must be collected by a minor GC.
    if FlagValues::SINGLE_GENERATION.to_bool()
        || (*V8_FLAGS.p()).gc_global.to_bool()
        || (*V8_FLAGS.p()).stress_compaction.to_bool()
    {
        return;
    }
    rt::object!(manual_gc_scope = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut isolate::Isolate));
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    *SAMPLE_CONTEXT_CALLS.p() = 0;
    check!(HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC, Some(counting_sample_context_extractor)), c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC, CountingSampleContextExtractor)");
    compile_run_str(c"for (var i = 0; i < 500; i++) new Array(10);\n".as_ptr());
    {
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
        invoke_minor_gc(CcTest::heap());
    }
    check!(
        Heap::is_young_generation_collector(Heap::current_or_last_garbage_collector(CcTest::heap())),
        c"i::Heap::IsYoungGenerationCollector( CcTest::heap()->current_or_last_garbage_collector())"
    );
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let object = profile.arrow();
    let _cmp = cmp_gt_impl_lhs_i32::<usize>(
        check_counting_sample_contexts(sampling_heap_profiler::AllocationProfile::get_samples(
            object as *mut sampling_heap_profiler::AllocationProfile,
        )),
        0,
    );
    rt::check!(_cmp, v8_fatal, c"CheckCountingSampleContexts(profile->GetSamples()) > 0");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT_MINOR_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_context_minor_gc() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT_MINOR_GC.p(),
        Some(test_sampling_heap_profiler_sample_context_minor_gc),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleContextMinorGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT_MINOR_GC.p());
}

pub unsafe fn test_sampling_heap_profiler_null_sample_context() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    {
        let mut t = rt::room!([Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>; 2]);
        *(&raw mut t as *mut Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>) = None;
        *(&raw mut t as *mut Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>).add(1) =
            Some(null_sample_context_extractor);
        let range = initializer_list::<Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>> {
            __begin: &raw mut t as *const Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
            __size: 2,
        };
        for extractor in rt::values(range.begin(), range.end()) {
            *SAMPLE_CONTEXT_CALLS.p() = 0;
            check!(
                HeapProfiler::start_sampling_heap_profiler(
                    heap_profiler,
                    64,
                    16,
                    HeapProfiler::SAMPLING_NO_FLAGS,
                    extractor
                ),
                c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingNoFlags, extractor)"
            );
            compile_run_str(
                c"var retained = [];\nfor (var i = 0; i < 100; i++) retained.push(new Array(10));\n".as_ptr(),
            );
            rt::scoped!(
                UniquePtrAllocationProfile,
                profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
            );
            rt::check!(profile.to_bool(), v8_fatal, c"profile");
            let object = profile.arrow();
            rt::check!(
                !VectorAllocationProfileSample::empty(sampling_heap_profiler::AllocationProfile::get_samples(
                    object as *mut sampling_heap_profiler::AllocationProfile
                )),
                v8_fatal,
                c"!profile->GetSamples().empty()"
            );
            let object_2 = profile.arrow();
            let range_2: *const VectorAllocationProfileSample = sampling_heap_profiler::AllocationProfile::get_samples(
                object_2 as *mut sampling_heap_profiler::AllocationProfile,
            );
            for sample in rt::each(
                VectorAllocationProfileSample::begin_const(range_2).__i,
                VectorAllocationProfileSample::end_const(range_2).__i,
            ) {
                check_null!((*sample).context, c"(sample.context) == nullptr");
            }
            check_eq_4!(
                extractor.is_none(),
                *SAMPLE_CONTEXT_CALLS.p() == 0,
                c"extractor == nullptr == sample_context_calls == 0"
            );
            HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
        }
    }
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_NULL_SAMPLE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_null_sample_context() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_NULL_SAMPLE_CONTEXT.p(),
        Some(test_sampling_heap_profiler_null_sample_context),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerNullSampleContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_NULL_SAMPLE_CONTEXT.p());
}

pub static LOOKUP_MAP: rt::Global<*mut Global<v8_container::Map>> =
    rt::Global::new(std::ptr::null_mut::<Global<v8_container::Map>>());

pub static LOOKUP_KEY: rt::Global<*mut Global<Object>> = rt::Global::new(std::ptr::null_mut::<Global<Object>>());

pub static LOOKUP_HITS: rt::Global<i32> = rt::Global::new(0);

pub static LOOKUP_FAILURES: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn map_lookup_sample_context_extractor(isolate: *mut Isolate) -> *mut rt::c_void {
    let mut found = false;
    v8_container::Map::get_value(
        Local::<v8_container::Map>::arrow(&PersistentBase::<v8_container::Map>::get(
            *LOOKUP_MAP.p() as *const PersistentBase<v8_container::Map>,
            isolate,
        )),
        Local::<Value>::from_local_object(PersistentBase::<Object>::get(
            *LOOKUP_KEY.p() as *const PersistentBase<Object>,
            isolate,
        )),
        &raw mut found,
    );
    if found {
        *LOOKUP_HITS.p() = (*LOOKUP_HITS.p()).wrapping_add(1);
    } else {
        *LOOKUP_FAILURES.p() = (*LOOKUP_FAILURES.p()).wrapping_add(1);
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn test_sampling_heap_profiler_map_lookup_in_extractor() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    rt::scoped!(
        Global<v8_container::Map>,
        map = Global::<v8_container::Map>::with_isolate(
            isolate,
            compile_run_str(c"var key = {}; var map = new Map([[key, 1]]); map".as_ptr()).as_map()
        )
    );
    rt::scoped!(Global<Object>, key = Global::<Object>::with_isolate(isolate, compile_run_str(c"key".as_ptr()).as_()));
    *LOOKUP_MAP.p() = &raw mut map;
    *LOOKUP_KEY.p() = &raw mut key;
    *LOOKUP_FAILURES.p() = 0;
    *LOOKUP_HITS.p() = 0;
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    check!(HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_NO_FLAGS, Some(map_lookup_sample_context_extractor)), c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingNoFlags, MapLookupSampleContextExtractor)");
    // Growing and shrinking the Map allocates replacement tables, so some
    // lookups run before the replacement is installed. They must still find
    // the key.
    compile_run_str(c"for (var i = 0; i < 100; i++) {\n  var others = [];\n  for (var j = 0; j < 40; j++) others.push({});\n  for (var j = 0; j < 40; j++) map.set(others[j], j);\n  for (var j = 0; j < 40; j++) map.delete(others[j]);\n}\n".as_ptr());
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    *LOOKUP_MAP.p() = std::ptr::null_mut::<Global<v8_container::Map>>();
    *LOOKUP_KEY.p() = std::ptr::null_mut::<Global<Object>>();
    check_gt!(*LOOKUP_HITS.p(), 0, c"lookup_hits > 0");
    check_eq!(0, *LOOKUP_FAILURES.p(), c"0 == lookup_failures");
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_MAP_LOOKUP_IN_EXTRACTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_map_lookup_in_extractor() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_MAP_LOOKUP_IN_EXTRACTOR.p(),
        Some(test_sampling_heap_profiler_map_lookup_in_extractor),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerMapLookupInExtractor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_MAP_LOOKUP_IN_EXTRACTOR.p());
}

pub unsafe fn test_heap_snapshot_prototype_not_js_receiver() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    compile_run_str(c"function object() {}object.prototype = 42;".as_ptr());
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_PROTOTYPE_NOT_JS_RECEIVER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_prototype_not_js_receiver() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_PROTOTYPE_NOT_JS_RECEIVER.p(),
        Some(test_heap_snapshot_prototype_not_js_receiver),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotPrototypeNotJSReceiver".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_PROTOTYPE_NOT_JS_RECEIVER.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_during_deopt() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    // Suppress randomness to avoid flakiness in tests.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    // Small sample interval to force each object to be sampled.
    HeapProfiler::start_sampling_heap_profiler(
        heap_profiler,
        TAGGED_SIZE as usize,
        16,
        HeapProfiler::SAMPLING_NO_FLAGS,
        None,
    );
    // Lazy deopt from runtime call from inlined callback function.
    let source: *const i8 = c"var b =   [1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25];(function f() {  var result = 0;  var lazyDeopt = function(deopt) {    var callback = function(v,i,o) {      result += i;      if (i == 13 && deopt) {          %DeoptimizeNow();      }      return v;    };    b.map(callback);  };  %PrepareFunctionForOptimization(lazyDeopt);  lazyDeopt();  lazyDeopt();  %OptimizeFunctionOnNextCall(lazyDeopt);  lazyDeopt();  lazyDeopt(true);  lazyDeopt();})();".as_ptr();
    compile_run_str(source);
    // Should not crash.

    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_DURING_DEOPT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_during_deopt() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_DURING_DEOPT.p(),
        Some(test_sampling_heap_profiler_sample_during_deopt),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerSampleDuringDeopt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_DURING_DEOPT.p());
}

pub unsafe fn test_sampling_heap_profiler_function_name_change() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    if (*V8_FLAGS.p()).flush_bytecode.to_bool() || (*V8_FLAGS.p()).flush_baseline_code.to_bool() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_flush_code, true);
        FlagList::enforce_flag_implications();
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).sampling_heap_profiler_suppress_randomness, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    if (*V8_FLAGS.p()).stress_sampling_allocation_profiler.to_i32() > 0 {
        HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
    }
    check!(
        HeapProfiler::start_sampling_heap_profiler(heap_profiler, 64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None),
        c"heap_profiler->StartSamplingHeapProfiler(64)"
    );
    compile_run_str(c"var retained = [];\nfunction Outer() {\n  return (function() {\n    var a = {};\n    a.b = function() {\n      for (var i = 0; i < 128; ++i) retained.push(new Array(64));\n    };\n    a.b();\n  });\n}\nvar inner = Outer();\ninner();\n%CollectGarbage(0);\ninner();\nfunction runEvalClass() {\n  var C = eval('class C extends Array {}; for (var i = 0; i < 128; ++i) retained.push(new Array(64)); C');\n  for (var i = 0; i < 128; ++i) retained.push(new C(64));\n}\nrunEvalClass();\n".as_ptr());
    rt::scoped!(
        UniquePtrAllocationProfile,
        profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(heap_profiler))
    );
    rt::check!(profile.to_bool(), v8_fatal, c"profile");
    let object = profile.arrow();
    rt::check!(
        !VectorAllocationProfileSample::empty(sampling_heap_profiler::AllocationProfile::get_samples(
            object as *mut sampling_heap_profiler::AllocationProfile
        )),
        v8_fatal,
        c"!profile->GetSamples().empty()"
    );
    if (*V8_FLAGS.p()).lazy.to_bool() {
        let expected_ab_name: *const i8 =
            if (*V8_FLAGS.p()).max_lazy.to_bool() { c"a.b".as_ptr() } else { c"Outer.a.b".as_ptr() };
        let mut path_to_ab: [*const i8; 3] = [rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr(), expected_ab_name];
        let node_ab = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 3>(&raw mut path_to_ab),
        );
        check_not_null!(node_ab, c"(node_ab) != nullptr");
        check_gt!(number_of_allocations(node_ab), 0, c"NumberOfAllocations(node_ab) > 0");
    } else {
        let mut path_to_script: [*const i8; 1] = [rt::EMPTY.as_ptr()];
        let node_script = find_allocation_profile_node(
            LocalContext::isolate(env),
            profile.get(),
            array_vector::<*const i8, 1>(&raw mut path_to_script),
        );
        check_not_null!(node_script, c"(node_script) != nullptr");
        let _cmp = cmp_ge_impl(VectorAllocationProfileNode::size(&raw const (*node_script).children), 2);
        rt::check!(_cmp, v8_fatal, c"node_script->children.size() >= 2u");
    }
    let mut path_to_eval: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"runEvalClass".as_ptr(), rt::EMPTY.as_ptr()];
    let node_eval = find_allocation_profile_node(
        LocalContext::isolate(env),
        profile.get(),
        array_vector::<*const i8, 3>(&raw mut path_to_eval),
    );
    check_not_null!(node_eval, c"(node_eval) != nullptr");
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_FUNCTION_NAME_CHANGE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_function_name_change() {
    CcTest::construct(
        REGISTER_TEST_SAMPLING_HEAP_PROFILER_FUNCTION_NAME_CHANGE.p(),
        Some(test_sampling_heap_profiler_function_name_change),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"SamplingHeapProfilerFunctionNameChange".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_FUNCTION_NAME_CHANGE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestQueryObjectPredicate {
    pub base: QueryObjectPredicate,
    pub context: Local<Context>,
    pub symbol: Local<Symbol>,
}

impl TestQueryObjectPredicate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { QueryObjectPredicate::destroy(this as *mut QueryObjectPredicate); }

    #[inline]
    pub unsafe fn new(context: Local<Context>, symbol: Local<Symbol>) -> Self {
        let mut this = Self { base: QueryObjectPredicate::new(), context, symbol };
        this.base.vptr = &raw const TEST_QUERY_OBJECT_PREDICATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn filter(this: *mut Self, object: Local<Object>) -> bool {
        Object::has_own_property(
            Local::<Object>::arrow(&raw const object),
            (*this).context,
            Local::<Name>::from_local_symbol((*this).symbol),
        )
        .from_maybe(&false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestQueryObjectPredicateVtable {
    pub destroy: unsafe fn(*mut TestQueryObjectPredicate),
    pub delete: unsafe fn(*mut TestQueryObjectPredicate),
    pub filter: unsafe fn(*mut TestQueryObjectPredicate, usize) -> bool,
}

pub static TEST_QUERY_OBJECT_PREDICATE_VTABLE: rt::Const<(rt::VTable<TestQueryObjectPredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestQueryObjectPredicateVtable {
            destroy: TestQueryObjectPredicate::destroy,
            delete: |p0| unsafe {
                TestQueryObjectPredicate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            filter: |p0, p1| unsafe { TestQueryObjectPredicate::filter(p0, rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeAllQueryObjectPredicate {
    pub base: QueryObjectPredicate,
}

impl IncludeAllQueryObjectPredicate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { QueryObjectPredicate::destroy(this as *mut QueryObjectPredicate); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: QueryObjectPredicate::new() };
        this.base.vptr = &raw const INCLUDE_ALL_QUERY_OBJECT_PREDICATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn filter(this: *mut Self, object: Local<Object>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeAllQueryObjectPredicateVtable {
    pub destroy: unsafe fn(*mut IncludeAllQueryObjectPredicate),
    pub delete: unsafe fn(*mut IncludeAllQueryObjectPredicate),
    pub filter: unsafe fn(*mut IncludeAllQueryObjectPredicate, usize) -> bool,
}

pub static INCLUDE_ALL_QUERY_OBJECT_PREDICATE_VTABLE: rt::Const<(rt::VTable<IncludeAllQueryObjectPredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncludeAllQueryObjectPredicateVtable {
            destroy: IncludeAllQueryObjectPredicate::destroy,
            delete: |p0| unsafe {
                IncludeAllQueryObjectPredicate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            filter: |p0, p1| unsafe { IncludeAllQueryObjectPredicate::filter(p0, rt::same_bytes(p1)) },
        },
    },));

pub unsafe fn test_query_objects() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    let sym = Symbol::make(isolate, v8_str(c"query_object_test".as_ptr()));
    Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
        context,
        Local::<Value>::from_local(v8_str(c"test_symbol".as_ptr())),
        Local::<Value>::from_local_symbol(sym),
    )
    .check();
    let arr = compile_run_str(c"\n      const arr = [];\n      for (let i = 0; i < 10; ++i) {\n        arr.push({[test_symbol]: true});\n      }\n      arr;\n    ".as_ptr());
    Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
        context,
        Local::<Value>::from_local(v8_str(c"arr".as_ptr())),
        arr,
    )
    .check();
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    {
        let mut predicate = TestQueryObjectPredicate::new(context, sym);
        rt::scoped!(VectorObjectGlobalAllocator, out = VectorObjectGlobalAllocator::new());
        HeapProfiler::query_objects(
            heap_profiler,
            context,
            &raw mut predicate as *mut QueryObjectPredicate,
            &raw mut out,
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorObjectGlobalAllocator::size(&raw const out), 10);
        rt::check!(_cmp, v8_fatal, c"out.size() == 10");
        let mut i: usize = 0;
        while i < VectorObjectGlobalAllocator::size(&raw const out) {
            check!(
                Object::has_own_property(
                    Local::<Object>::arrow(&PersistentBase::<Object>::get(
                        VectorObjectGlobalAllocator::index(&raw mut out, i) as *const PersistentBase<Object>,
                        isolate
                    )),
                    context,
                    Local::<Name>::from_local_symbol(sym)
                )
                .from_maybe(&false),
                c"out[i].Get(isolate)->HasOwnProperty(context, sym).FromMaybe(false)"
            );
            i += 1;
        }
    }
    {
        let mut predicate = IncludeAllQueryObjectPredicate::new();
        rt::scoped!(VectorObjectGlobalAllocator, out = VectorObjectGlobalAllocator::new());
        HeapProfiler::query_objects(
            heap_profiler,
            context,
            &raw mut predicate as *mut QueryObjectPredicate,
            &raw mut out,
        );
        let _cmp = cmp_ge_impl_i32_usize(VectorObjectGlobalAllocator::size(&raw const out), 10);
        rt::check!(_cmp, v8_fatal, c"out.size() >= 10");
    }
}

pub static REGISTER_TEST_QUERY_OBJECTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_objects() {
    CcTest::construct(
        REGISTER_TEST_QUERY_OBJECTS.p(),
        Some(test_query_objects),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"QueryObjects".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_OBJECTS.p());
}

pub unsafe fn test_weak_reference() {
    let isolate = CcTest::isolate();
    let i_isolate = CcTest::i_isolate();
    let factory = isolate::Isolate::factory(i_isolate);
    let _scope = rt::scoped(handles::HandleScope::new(i_isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    // Create a FeedbackVector.
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        Isolate::get_current_context(isolate),
        String::new_from_utf8_literal_with_type::<18, 18>(
            isolate,
            rt::literal(b"function foo() {}\0"),
            NewStringType::Normal,
        ),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let value = Script::run(Local::<Script>::arrow(&raw const script), Isolate::get_current_context(isolate));
    check!(!value.is_empty(), c"!value.IsEmpty()");
    let obj =
        DirectHandle::<objects::Object>::from_direct_handle_js_function(Utils::open_direct_handle_script(Local::<
            Script,
        >::deref(
            &raw const script,
        )));
    let shared_function = DirectHandle::<SharedFunctionInfo>::with_object(
        JSFunction::shared(
            cast::<TaggedObject, Tagged<JSFunction>, JSFunction, objects::Object>(obj.deref_object()).arrow(),
        ),
        i_isolate,
    );
    let feedback_cell_array = ClosureFeedbackCellArray::make(i_isolate, shared_function, AllocationType::Young);
    DirectHandle::<FeedbackVector>::from_handle(Factory::new_feedback_vector(
        factory,
        shared_function,
        feedback_cell_array,
        direct_handle_tagged::<Tagged<FeedbackCell>, FeedbackCell>(
            JSFunction::raw_feedback_cell(
                cast::<TaggedObject, Tagged<JSFunction>, JSFunction, objects::Object>(obj.deref_object()).arrow(),
            ),
            i_isolate,
        ),
    ));
    // Create a Code object.
    rt::object!(
        assm = Assembler::construct_zone(
            &<variant_2<*mut Zone, *mut AccountingAllocator>>::new(isolate::Isolate::allocator(i_isolate)),
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                is_wasm: false
            },
            UniquePtrAssemblerBuffer::new()
        )
    );
    Assembler::nop(assm); // supported on all architectures
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(assm, i_isolate, &raw mut desc);
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(i_isolate, &raw const desc, CodeKind::FOR_TESTING));
        DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
    };
    check!(is_code_heap_object(code.deref().base), c"IsCode(*code)");
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
}

pub static REGISTER_TEST_WEAK_REFERENCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_weak_reference() {
    CcTest::construct(
        REGISTER_TEST_WEAK_REFERENCE.p(),
        Some(test_weak_reference),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"WeakReference".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WEAK_REFERENCE.p());
}

pub unsafe fn test_bug8373_1() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::start_sampling_heap_profiler(heap_profiler, 100, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    // Causes the StringsStorage to be deleted.
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
    // Triggers an allocation sample that tries to use the StringsStorage.
    for _ in 0..2i32 * 1024 {
        compile_run_str(c"new Array(64);new Uint8Array(16);".as_ptr());
    }
    HeapProfiler::stop_sampling_heap_profiler(heap_profiler);
}

pub static REGISTER_TEST_BUG8373_1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bug8373_1() {
    CcTest::construct(
        REGISTER_TEST_BUG8373_1.p(),
        Some(test_bug8373_1),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"Bug8373_1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUG8373_1.p());
}

pub unsafe fn test_bug8373_2() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    // Causes the StringsStorage to be deleted.
    HeapProfiler::delete_all_heap_snapshots(heap_profiler);
    // Triggers an allocations that try to use the StringsStorage.
    for _ in 0..2i32 * 1024 {
        compile_run_str(c"new Array(64);new Uint8Array(16);".as_ptr());
    }
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_BUG8373_2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bug8373_2() {
    CcTest::construct(
        REGISTER_TEST_BUG8373_2.p(),
        Some(test_bug8373_2),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"Bug8373_2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUG8373_2.p());
}

pub unsafe fn test_heap_snapshot_delete_during_take_snapshot() {
    // Check that a heap snapshot can be deleted during GC while another one
    // is being taken.

    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
    let heap_profiler = Isolate::get_heap_profiler(LocalContext::isolate(env));
    let mut gc_calls: i32 = 0;
    rt::scoped!(Global<Object>, handle = Global::<Object>::new());
    let isolate = LocalContext::isolate(env);
    let heap = isolate::Isolate::heap(isolate as *mut isolate::Isolate);
    {
        let data = rt::new_at(
            rt::operator_new(size_of::<WeakData>()) as *mut WeakData,
            WeakData {
                snapshot: HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new()),
                gc_calls: &raw mut gc_calls,
                handle: &raw mut handle,
            },
        );
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        PersistentBase::<Object>::reset_with_isolate(&raw mut handle.base, isolate, &Object::make(isolate));
        PersistentBase::<Object>::set_weak_with_parameter::<WeakData>(
            &raw mut handle.base,
            data,
            TestHeapSnapshotDeleteDuringTakeSnapshotClosure::to_fn(&TestHeapSnapshotDeleteDuringTakeSnapshotClosure {
                _empty: 0,
            }),
            WeakCallbackType::Parameter,
        );
    }
    check_eq!(gc_calls, 0, c"gc_calls == 0");
    // We need to invoke GC without stack, otherwise some objects may survive.
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
    // For the same reason, we need to take the snapshot without scanning the
    // stack.
    let mut options = HeapSnapshotOptions::new();
    options.stack_state = EmbedderStackState::NoHeapPointers;
    check!(
        validate_snapshot(HeapProfiler::take_heap_snapshot(heap_profiler, &raw const options), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot(options))"
    );
    check_eq!(gc_calls, 1, c"gc_calls == 1");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_DELETE_DURING_TAKE_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_delete_during_take_snapshot() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_DELETE_DURING_TAKE_SNAPSHOT.p(),
        Some(test_heap_snapshot_delete_during_take_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotDeleteDuringTakeSnapshot".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_DELETE_DURING_TAKE_SNAPSHOT.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakData {
    pub snapshot: *const HeapSnapshot,
    pub gc_calls: *mut i32,
    pub handle: *mut Global<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotDeleteDuringTakeSnapshotClosure {
    pub _empty: u8,
}

impl TestHeapSnapshotDeleteDuringTakeSnapshotClosure {
    #[inline]
    pub unsafe fn __invoke(data: *const WeakCallbackInfo<WeakData>) { Self::call(std::ptr::null::<Self>(), data); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const WeakCallbackInfo<WeakData>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *const WeakCallbackInfo<WeakData>) {
        rt::scoped!(
            UniquePtrWeakData,
            weakdata = UniquePtrWeakData::with_p(<WeakCallbackInfo<WeakData>>::get_parameter(data))
        );
        HeapSnapshot::delete((*weakdata.arrow()).snapshot as *mut HeapSnapshot);
        let p = (*weakdata.arrow()).gc_calls;
        *p = (*p).wrapping_add(1);
        PersistentBase::<Object>::reset((*weakdata.arrow()).handle as *mut PersistentBase<Object>);
    }
}

pub unsafe fn test_object_retained_in_handle() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut isolate::Isolate;
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    // Allocate an array and keep a handle to it.
    let handle = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
        1024,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    // Make sure to keep the handle alive.
    check!(!handle.is_null(), c"!handle.is_null()");
}

pub static REGISTER_TEST_OBJECT_RETAINED_IN_HANDLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_retained_in_handle() {
    CcTest::construct(
        REGISTER_TEST_OBJECT_RETAINED_IN_HANDLE.p(),
        Some(test_object_retained_in_handle),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ObjectRetainedInHandle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_RETAINED_IN_HANDLE.p());
}

pub unsafe fn test_object_retained_in_direct_handle() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut isolate::Isolate;
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    // Allocate an array and keep a direct handle to it.
    let direct: DirectHandle<fixed_array::FixedArray> = {
        // Make sure the temporary indirect handle goes away.
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            1024,
            AllocationType::Young,
            AllocationHint::new(),
        ))
    };
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    // Make sure to keep the handle alive.
    check!(!direct.is_null(), c"!direct.is_null()");
}

pub static REGISTER_TEST_OBJECT_RETAINED_IN_DIRECT_HANDLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_retained_in_direct_handle() {
    CcTest::construct(
        REGISTER_TEST_OBJECT_RETAINED_IN_DIRECT_HANDLE.p(),
        Some(test_object_retained_in_direct_handle),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"ObjectRetainedInDirectHandle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_RETAINED_IN_DIRECT_HANDLE.p());
}

/// Regression test for crbug.com/579051834: The allocation tracker computes
/// line ends of scripts lazily inside a no-GC scope. This must not allocate on
/// the V8 heap (e.g. by flattening a non-flat script source).
pub unsafe fn test_allocation_tracker_cons_string_script_source() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut isolate::Isolate;
    let factory = isolate::Isolate::factory(i_isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let part1: *const i8 = c"function allocateOnHeap() {\n".as_ptr();
    let part2: *const i8 = c"  return new Array(10000);\n}\nallocateOnHeap;".as_ptr();
    let mut full_source = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), part1, rt::zeroed!(allocator<i8>));
        add_move_str(&raw mut full_source, t.live(), part2);
    }
    let _full_source = rt::guard(&raw mut full_source);
    let fn_ = compile_run_str(<basic_string<i8>>::c_str(&raw const full_source)).as_function();
    // Make sure the function is compiled, since compiling it would flatten the
    // source again.
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const fn_),
        LocalContext::local(env),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(env))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    // Replace the script source with an equivalent non-flat ConsString.
    let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&raw const fn_)),
    );
    let script = DirectHandle::<script::Script>::with_object(
        cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(SharedFunctionInfo::script(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        )),
        i_isolate,
    );
    let cons_source = DirectHandle::<string::String>::from_handle(
        FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                part1,
                AllocationType::Young,
            ),
            FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                part2,
                AllocationType::Young,
            ),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    script::Script::set_source(
        script.arrow().arrow().arrow(),
        TaggedStringUnion::from_tagged::<string::String>(cons_source.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    check!(!string::String::is_flat(cons_source.arrow().arrow().arrow()), c"!cons_source->IsFlat()");
    check!(!script::Script::has_line_ends(script.arrow().arrow().arrow()), c"!script->has_line_ends()");
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    HeapProfiler::start_tracking_heap_objects(heap_profiler, true);
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const fn_),
        LocalContext::local(env),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(env))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    HeapProfiler::stop_tracking_heap_objects(heap_profiler);
}

pub static REGISTER_TEST_ALLOCATION_TRACKER_CONS_STRING_SCRIPT_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocation_tracker_cons_string_script_source() {
    CcTest::construct(
        REGISTER_TEST_ALLOCATION_TRACKER_CONS_STRING_SCRIPT_SOURCE.p(),
        Some(test_allocation_tracker_cons_string_script_source),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"AllocationTrackerConsStringScriptSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATION_TRACKER_CONS_STRING_SCRIPT_SOURCE.p());
}

pub unsafe fn test_heap_snapshot_with_wasm_instance() {
    rt::object!(
        env2 = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env2);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let i_isolate = isolate as *mut isolate::Isolate;
    let heap_profiler = Isolate::get_heap_profiler(isolate);
    rt::object!(
        zone = Zone::construct(isolate::Isolate::allocator(i_isolate), c"TestHeapSnapshotWithWasmInstance".as_ptr())
    );
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    rt::object!(module_builder = WasmModuleBuilder::construct(zone));
    WasmModuleBuilder::write_to(module_builder, &raw mut buffer);
    let context = Isolate::get_current_context(isolate);
    // Get the "WebAssembly.Module" and "WebAssembly.Instance" functions.
    let get_property = TestHeapSnapshotWithWasmInstanceClosure { context, isolate };
    let wasm_class = TestHeapSnapshotWithWasmInstanceClosure::call(
        &raw const get_property,
        Context::global(Local::<Context>::arrow(&raw const context)),
        c"WebAssembly".as_ptr(),
    );
    let module_class =
        TestHeapSnapshotWithWasmInstanceClosure::call(&raw const get_property, wasm_class, c"Module".as_ptr());
    let instance_class =
        TestHeapSnapshotWithWasmInstanceClosure::call(&raw const get_property, wasm_class, c"Instance".as_ptr());
    // Create an arraybuffer with the wire bytes.
    let buf = ArrayBuffer::make_usize(
        isolate,
        ZoneBuffer::size(&raw const buffer),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    rt::memcpy(
        BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const buf) as *mut ArrayBufferBase
            ))
            .0
            .arrow(),
        ),
        ZoneBuffer::data(&raw const buffer) as *const rt::c_void,
        ZoneBuffer::size(&raw const buffer),
    );
    // Now call the "WebAssembly.Module" function with the array buffer.
    let mut module_args: [Local<Value>; 1] = [Local::<Value>::from_local_array_buffer(buf)];
    let module_object = MaybeLocal::<Value>::to_local_checked(&mut Object::call_as_constructor(
        Local::<Object>::arrow(&raw const module_class),
        context,
        arraysize_2!(module_args),
        &raw mut module_args as *mut Local<Value>,
    ));
    let set_property = TestHeapSnapshotWithWasmInstanceClosure_2 { context, isolate };
    // Store the module as global "module".
    TestHeapSnapshotWithWasmInstanceClosure_2::call(
        &raw const set_property,
        Context::global(Local::<Context>::arrow(&raw const context)),
        c"module".as_ptr(),
        module_object,
    );
    // Create a Wasm instance by calling "WebAssembly.Instance" with the module.
    let mut instance_args: [Local<Value>; 1] = [module_object];
    let instance_object = MaybeLocal::<Value>::to_local_checked(&mut Object::call_as_constructor(
        Local::<Object>::arrow(&raw const instance_class),
        context,
        arraysize_2!(instance_args),
        &raw mut instance_args as *mut Local<Value>,
    ));
    // Store the instance object as global "instance".
    TestHeapSnapshotWithWasmInstanceClosure_2::call(
        &raw const set_property,
        Context::global(Local::<Context>::arrow(&raw const context)),
        c"instance".as_ptr(),
        instance_object,
    );
    // Now take a snapshot and check the representation of the Wasm objects.
    let snapshot = HeapProfiler::take_heap_snapshot(heap_profiler, &HeapSnapshotOptions::new());
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    // Check the properties of the global "instance" (adapt this when fields are
    // added or removed).
    let instance_node =
        self::get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"instance".as_ptr());
    check_not_null!(instance_node, c"(instance_node) != nullptr");
    {
        rt::temp!(t, [basic_string<i8>; 5]);
        let a = t.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a, c"__proto__".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(1), c"exports".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(2), c"map".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(3), c"module_object".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(4), c"trusted_data".as_ptr(), rt::zeroed!(allocator<i8>));
        check_properties(
            isolate,
            instance_node,
            initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 5 },
        );
    }
    // Check the properties of the WasmTrustedInstanceData.
    let trusted_instance_data_node =
        self::get_property(isolate, instance_node, v8_profiler::HeapGraphEdgeType::Internal, c"trusted_data".as_ptr());
    check_not_null!(trusted_instance_data_node, c"(trusted_instance_data_node) != nullptr");
    {
        rt::temp!(t, [basic_string<i8>; 10]);
        let a = t.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a, c"data_segments".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(1), c"dispatch_table0".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            a.add(2),
            c"dispatch_table_for_imports".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(a.add(3), c"dispatch_tables".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(4), c"instance_object".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(5), c"managed_native_module".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(6), c"map".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(7), c"memory_bases_and_sizes".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(8), c"native_context".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(
            a.add(9),
            c"shared_memory_backing_stores".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        check_properties(
            isolate,
            trusted_instance_data_node,
            initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 10 },
        );
    }
    // "module_object" should be the same as the global "module".
    let module_node = self::get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"module".as_ptr());
    check_not_null!(module_node, c"(module_node) != nullptr");
    let _cmp = cmp_eq_impl_ptr_ptr_4::<HeapGraphNode>(
        module_node,
        self::get_property(isolate, instance_node, v8_profiler::HeapGraphEdgeType::Internal, c"module_object".as_ptr()),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"module_node == GetProperty(isolate, instance_node, v8::HeapGraphEdge::kInternal, \"module_object\")"
    );
    // Check that all properties of the WasmModuleObject are there (adapt this
    // when fields are added or removed).
    {
        rt::temp!(t, [basic_string<i8>; 4]);
        let a = t.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a, c"__proto__".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(1), c"managed_native_module".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(2), c"map".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a.add(3), c"script".as_ptr(), rt::zeroed!(allocator<i8>));
        check_properties(
            isolate,
            module_node,
            initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 4 },
        );
    }
    // Check the "managed_native_module" specifically. It should say
    // "CppGCManaged<wasm::NativeModule>" and should have a reasonable size.
    let managed_node = self::get_property(
        isolate,
        module_node,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"managed_native_module".as_ptr(),
    );
    check_not_null!(managed_node, c"(managed_node) != nullptr");
    rt::object!(
        managed_name = Utf8Value::construct(isolate, Local::<Value>::from_local(HeapGraphNode::get_name(managed_node)))
    );
    let _cmp = cmp_eq_impl_string_view(
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"system / CppGCManaged (WasmNativeModule)".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8>::from_s(Utf8Value::deref(managed_name)),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string_view{\"system / CppGCManaged (WasmNativeModule)\"} == std::string_view{*managed_name}"
    );
    // The size of the CppGCManaged is computed from the size of the NativeModule.
    // This is multiple kB, just conservatively assume >= 500b here.
    let _cmp = cmp_le_impl_i32_2(500, HeapGraphNode::get_shallow_size(managed_node));
    rt::check!(_cmp, v8_fatal, c"500 <= managed_node->GetShallowSize()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_WITH_WASM_INSTANCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_with_wasm_instance() {
    CcTest::construct(
        REGISTER_TEST_HEAP_SNAPSHOT_WITH_WASM_INSTANCE.p(),
        Some(test_heap_snapshot_with_wasm_instance),
        c"../../test/cctest/test-heap-profiler.cc".as_ptr(),
        c"HeapSnapshotWithWasmInstance".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_WITH_WASM_INSTANCE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotWithWasmInstanceClosure {
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
}

impl TestHeapSnapshotWithWasmInstanceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local<Object>, property_name: *const i8) -> Local<Object> {
        let name = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            (*this).isolate,
            property_name,
            NewStringType::Internalized,
            -1,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const obj),
            (*this).context,
            Local::<Value>::from_local(name),
        ))
        .as_()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestHeapSnapshotWithWasmInstanceClosure_2 {
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
}

impl TestHeapSnapshotWithWasmInstanceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local<Object>, property_name: *const i8, value: Local<Value>) {
        let name = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            (*this).isolate,
            property_name,
            NewStringType::Internalized,
            -1,
        ));
        check!(
            Object::set(
                Local::<Object>::arrow(&raw const obj),
                (*this).context,
                Local::<Value>::from_local(name),
                value
            )
            .from_maybe(&false),
            c"obj->Set(context, name, value).FromMaybe(false)"
        );
    }
}
